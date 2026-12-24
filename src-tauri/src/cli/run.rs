//! `translate`: a run of the engine, followed on stderr and stopped cleanly.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::cli::args::TranslateArgs;
use crate::cli::output::{exit, CliError, CommandResult, Mark, Notice, Outcome, Ui};
use crate::cli::{glossary, projects, server, signals, Context};
use crate::commands::translate::{translate_all_core, CooldownSettings};
use crate::core::run_status::{RunState, RunStatusWriter};
use crate::domain::types::{Project, ProviderConfig};
use crate::llm::pipeline::PipelineError;
use crate::llm::progress::{RunEvent, RunEvents, RunSummary};
use crate::state::AppState;

/// Time between two progress lines.
const LINE_INTERVAL: Duration = Duration::from_secs(15);
/// How often a stop request is looked for.
const STOP_INTERVAL: Duration = Duration::from_millis(250);

pub async fn translate(context: &Context, args: TranslateArgs) -> CommandResult {
    let (config, mut warnings) = server::resolve(context, &args.model, true)?;
    let settings = context.settings()?;
    let state = context.state().await?;
    let project = projects::find(context, &state, &args.project.project).await?;
    let cooldown = CooldownSettings {
        threshold_secs: args.rest_every.unwrap_or(settings.rest_every_mins) * 60,
        duration_secs: args.rest.unwrap_or(settings.rest_mins) * 60,
    };
    let limit = args.limit.map(|limit| limit as usize);
    if let Some(message) = glossary::warn_if_never_scanned(context, &state, &project).await? {
        warnings.push(Notice {
            code: "glossary_never_scanned",
            message,
        });
    }

    for warning in &warnings {
        context.ui.notice(&format!("! {}", warning.message));
    }
    let reporter = Arc::new(Reporter::new(context, &state, &project, &config));
    let started = Instant::now();
    let outcome = {
        let stop = listen_for_stop(context, &state, &reporter)?;
        let outcome = translate_all_core(
            &state,
            &project.id,
            &config,
            cooldown,
            limit,
            reporter.as_ref(),
        )
        .await;
        stop.abort();
        outcome
    };
    let summary = outcome.map_err(|error| run_error(context, error, &project))?;
    let mut outcome = report(context, &state, &project, &summary).await?;
    outcome.warnings.splice(0..0, warnings);
    outcome.data["runId"] = json!(reporter.status.run_id());
    outcome.data["elapsedSecs"] = json!(started.elapsed().as_secs());
    outcome.data["server"] = json!({
        "provider": config.provider_id,
        "url": config.url,
        "model": config.model,
        "batchSize": config.batch_size,
        "profile": config.resource_profile,
    });
    Ok(outcome)
}

/// Stop the run at a signal, or at the request of another program. The engine
/// clears its own flag when the run starts: it is set again until the end.
fn listen_for_stop(
    context: &Context,
    state: &AppState,
    reporter: &Arc<Reporter>,
) -> Result<tokio::task::JoinHandle<()>, CliError> {
    let ui = context.ui.clone();
    let announce = move || {
        ui.notice(&ui.lang.tr(
            "Arrêt demandé : la requête en cours se termine (jusqu'à 180 s par essai). \
             Ctrl+C encore une fois : arrêt immédiat, sans elle.",
            "Stopping: the current request is ending (up to 180 s per attempt). \
             Ctrl+C once more: stop at once, without it.",
        ));
    };
    let cancel = Arc::clone(&state.translation_cancel);
    let first = {
        let (cancel, announce) = (Arc::clone(&cancel), announce.clone());
        move || {
            cancel.store(true, Ordering::SeqCst);
            announce();
        }
    };
    let stop: Arc<AtomicBool> =
        signals::listen(first).map_err(|error| context.engine_error(error))?;
    let reporter = Arc::clone(reporter);
    Ok(tokio::spawn(async move {
        loop {
            tokio::time::sleep(STOP_INTERVAL).await;
            if reporter.status.stop_requested() && !stop.swap(true, Ordering::SeqCst) {
                announce();
            }
            if stop.load(Ordering::SeqCst) {
                cancel.store(true, Ordering::SeqCst);
            }
        }
    }))
}

fn run_error(context: &Context, error: PipelineError, project: &Project) -> CliError {
    let lang = context.lang();
    match error {
        PipelineError::ProviderUnavailable { message, processed } => {
            let mut refused = server::provider_error(context, &message);
            if processed > 0 {
                let kept = lang.tr(
                    format!(
                        "{} lignes sont enregistrées. Relance « translate {} » : seul le reste \
                         sera traduit.",
                        lang.number(processed as i64),
                        project.id
                    ),
                    format!(
                        "{} lines are saved. Run \"translate {}\" again: only the rest will be \
                         translated.",
                        lang.number(processed as i64),
                        project.id
                    ),
                );
                let hint = refused.hint.take().unwrap_or_default();
                refused = refused.hint(format!("{hint}\n{kept}"));
            }
            refused.details(json!({ "processed": processed, "projectId": project.id }))
        }
        other => context.engine_error(other),
    }
}

async fn report(
    context: &Context,
    state: &AppState,
    project: &Project,
    summary: &RunSummary,
) -> CommandResult {
    let lang = context.lang();
    let number = |value: usize| lang.number(value as i64);
    let stats = projects::stats(context, state, &project.id).await?;
    let id = project.id.get(..8).unwrap_or(&project.id);
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "summary": summary,
        "stats": stats,
    }))
    .title(projects::project_title(project));
    if summary.count == 0 && !summary.cancelled {
        outcome = outcome.line(
            Mark::Ok,
            lang.tr(
                "Il ne reste rien à traduire.",
                "Nothing is left to translate.",
            ),
        );
    } else {
        outcome = outcome.line(
            Mark::Ok,
            lang.tr(
                format!("{} traduites", number(summary.translated)),
                format!("{} translated", number(summary.translated)),
            ),
        );
        if summary.needs_review > 0 {
            outcome = outcome.line(
                Mark::Warn,
                lang.tr(
                    format!("{} à revoir", number(summary.needs_review)),
                    format!("{} to review", number(summary.needs_review)),
                ),
            );
        }
        if summary.failed > 0 {
            outcome = outcome.line(
                Mark::Fail,
                lang.tr(
                    format!(
                        "{} en échec, laissées non traduites",
                        number(summary.failed)
                    ),
                    format!("{} failed, left untranslated", number(summary.failed)),
                ),
            );
        }
    }
    if summary.cancelled {
        outcome.exit = exit::INTERRUPTED;
        outcome.warn(
            "interrupted",
            lang.tr(
                "Arrêté avant la fin. Tout ce qui est traduit est enregistré ; relancer reprend \
                 le reste.",
                "Stopped before the end. Everything translated is saved; running it again does \
                 the rest.",
            ),
        );
    } else if summary.failed + summary.needs_review > 0 {
        outcome.exit = exit::TO_REVIEW;
    }
    if stats.resumable_count > 0 {
        outcome = outcome.next(format!("translate {id}"));
    }
    outcome = outcome.next(format!("qa {id}"));
    if stats.untranslated_count == 0 && stats.needs_review_count == 0 {
        outcome = outcome.next(format!("export {id}"));
    }
    Ok(outcome)
}

/// Follows a run: writes its state for the other programs, and tells the user.
struct Reporter {
    ui: Ui,
    status: RunStatusWriter,
    header: String,
    progress: Mutex<Progress>,
}

struct Progress {
    started: Instant,
    printed: Instant,
    done: usize,
    total: usize,
    cooling: bool,
}

impl Reporter {
    fn new(
        context: &Context,
        state: &AppState,
        project: &Project,
        config: &ProviderConfig,
    ) -> Self {
        let lang = context.lang();
        let header = lang.tr(
            format!(
                "{}\nModèle : {} ({}, {}), {} lignes par requête au plus",
                projects::project_title(project),
                config.model,
                config.provider_id,
                config.url,
                config.batch_size
            ),
            format!(
                "{}\nModel: {} ({}, {}), {} lines per request at most",
                projects::project_title(project),
                config.model,
                config.provider_id,
                config.url,
                config.batch_size
            ),
        );
        let now = Instant::now();
        Self {
            ui: context.ui.clone(),
            status: RunStatusWriter::new(
                &state.data_dir,
                &project.id,
                &config.provider_id,
                &config.model,
            ),
            header,
            progress: Mutex::new(Progress {
                started: now,
                printed: now,
                done: 0,
                total: 0,
                cooling: false,
            }),
        }
    }

    fn progress(&self) -> MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn started(&self, total: usize) {
        self.status.start(total);
        self.progress().total = total;
        let lang = self.ui.lang;
        self.ui.notice(&self.header);
        let count = lang.number(total as i64);
        self.ui.notice(&lang.tr(
            format!("{count} lignes à traduire. Ctrl+C : arrêter proprement."),
            format!("{count} lines to translate. Ctrl+C: stop cleanly."),
        ));
    }

    fn moved(&self, done: usize, total: usize) {
        self.status.update(|status| {
            status.done = done;
            status.total = total;
            status.state = RunState::Running;
        });
        let mut progress = self.progress();
        progress.done = done;
        progress.total = total;
        progress.cooling = false;
        if progress.printed.elapsed() >= LINE_INTERVAL {
            progress.printed = Instant::now();
            let line = progress_line(&self.ui, &progress);
            drop(progress);
            self.ui.notice(&line);
        }
    }

    fn cooling(&self, remaining_secs: u64) {
        let first = !std::mem::replace(&mut self.progress().cooling, true);
        self.status
            .update(|status| status.state = RunState::Cooling);
        if first {
            let minutes = remaining_secs.div_ceil(60);
            self.ui.notice(&self.ui.lang.tr(
                format!("Pause de {minutes} min pour ménager la machine."),
                format!("Resting for {minutes} min to spare the machine."),
            ));
        }
    }
}

/// `1 240 / 8 000 (15 %), environ 1 h 10 restantes`.
fn progress_line(ui: &Ui, progress: &Progress) -> String {
    let lang = ui.lang;
    let (done, total) = (progress.done, progress.total);
    let percent = (done * 100).checked_div(total).unwrap_or(100);
    let counts = format!(
        "{} / {} ({percent} %)",
        lang.number(done as i64),
        lang.number(total as i64)
    );
    match remaining(progress.started.elapsed(), done, total) {
        Some(left) => {
            let left = duration(left);
            lang.tr(
                format!("{counts}, environ {left} restantes"),
                format!("{counts}, about {left} left"),
            )
        }
        None => counts,
    }
}

/// Time left at the speed of the run so far, rests included.
fn remaining(elapsed: Duration, done: usize, total: usize) -> Option<Duration> {
    if done == 0 || done >= total {
        return None;
    }
    Some(elapsed.mul_f64((total - done) as f64 / done as f64))
}

/// `45 s`, `12 min`, `1 h 05`.
fn duration(duration: Duration) -> String {
    let secs = duration.as_secs();
    match secs {
        0..=59 => format!("{secs} s"),
        60..=3599 => format!("{} min", secs.div_ceil(60)),
        _ => format!("{} h {:02}", secs / 3600, secs % 3600 / 60),
    }
}

impl RunEvents for Reporter {
    fn emit(&self, event: RunEvent) {
        match event {
            RunEvent::Started { count } => self.started(count),
            RunEvent::Progress(progress) => self.moved(progress.done, progress.total),
            RunEvent::Cooling(cooling) => self.cooling(cooling.remaining_secs),
            RunEvent::Completed(summary) => self.status.finish(if summary.cancelled {
                RunState::Cancelled
            } else {
                RunState::Completed
            }),
            // The error itself is the answer of the command.
            RunEvent::Error(_) => self.status.finish(RunState::Failed),
            RunEvent::SegmentsUpdated(_) | RunEvent::Metrics(_) | RunEvent::PipelineMetrics(_) => {}
        }
    }

    fn file_started(&self, file_name: &str) {
        self.status
            .update(|status| status.file = Some(file_name.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_are_short() {
        let text = |secs| duration(Duration::from_secs(secs));
        assert_eq!(text(45), "45 s");
        assert_eq!(text(61), "2 min");
        assert_eq!(text(3900), "1 h 05");
    }

    #[test]
    fn the_time_left_follows_the_speed_so_far() {
        let minute = Duration::from_secs(60);
        assert_eq!(remaining(minute, 0, 10), None);
        assert_eq!(remaining(minute, 5, 20), Some(minute * 3));
        assert_eq!(remaining(minute, 20, 20), None);
    }
}
