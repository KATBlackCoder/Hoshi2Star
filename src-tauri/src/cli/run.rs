//! `translate`: a run of the engine, followed on stderr and stopped cleanly.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::cli::args::TranslateArgs;
use crate::cli::output::{exit, Block, CliError, CommandResult, Lang, Mark, Notice, Outcome, Ui};
use crate::cli::progress::Meter;
use crate::cli::{glossary, projects, server, signals, Context};
use crate::commands::translate::{translate_all_core, translate_renamed_core, CooldownSettings};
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
    let again = match &args.again {
        Some(name) => Some(glossary::known(context, &state, &project, name).await?),
        None => None,
    };
    if let Some(message) = glossary::warn_if_never_scanned(context, &state, &project).await? {
        warnings.push(Notice {
            code: "glossary_never_scanned",
            message,
        });
    }

    for warning in &warnings {
        context
            .ui
            .notice_block(Block::Line(Mark::Warn, warning.message.clone()));
    }
    let reporter = Arc::new(Reporter::new(context, &state, &project, &config));
    let started = Instant::now();
    let outcome = {
        let (_listening, stop) = listen_for_stop(context, &state, &reporter)?;
        let events = reporter.as_ref();
        let outcome = match &again {
            Some(entry) => {
                translate_renamed_core(&state, &project.id, entry, &config, cooldown, events).await
            }
            None => translate_all_core(&state, &project.id, &config, cooldown, limit, events).await,
        };
        stop.abort();
        reporter.meter.clear();
        outcome
    };
    let summary = outcome.map_err(|error| run_error(context, error, &project))?;
    let mut outcome = report(context, &state, &project, &summary, again.is_some()).await?;
    if context.ui.json {
        // A person has already read them, above the bar.
        outcome.warnings.splice(0..0, warnings);
    }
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
) -> Result<(signals::Listening, tokio::task::JoinHandle<()>), CliError> {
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
    let listening = signals::listen(first).map_err(|error| context.engine_error(error))?;
    let stop = listening.flag();
    let reporter = Arc::clone(reporter);
    let watch = tokio::spawn(async move {
        loop {
            tokio::time::sleep(STOP_INTERVAL).await;
            if reporter.status.stop_requested() && !stop.swap(true, Ordering::SeqCst) {
                announce();
            }
            if stop.load(Ordering::SeqCst) {
                cancel.store(true, Ordering::SeqCst);
            }
        }
    });
    Ok((listening, watch))
}

fn run_error(context: &Context, error: PipelineError, project: &Project) -> CliError {
    let lang = context.lang();
    match error {
        PipelineError::ProviderUnavailable { message, processed } => {
            let mut refused = server::provider_error(context, &message);
            if processed > 0 {
                let saved = lang.count(
                    processed,
                    ("ligne est enregistrée", "lignes sont enregistrées"),
                    ("line is saved", "lines are saved"),
                );
                let again = context.told(
                    lang.tr("Recommence plus tard", "Start again later"),
                    lang.tr(
                        format!("Relance « translate {} »", project.id),
                        format!("Run \"translate {}\" again", project.id),
                    ),
                );
                let kept = lang.tr(
                    format!("{saved}. {again} : seul le reste sera traduit."),
                    format!("{saved}. {again}: only the rest will be translated."),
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
    again: bool,
) -> CommandResult {
    let lang = context.lang();
    let stats = projects::stats(context, state, &project.id).await?;
    let id = project.id.get(..8).unwrap_or(&project.id);
    let mut outcome = Outcome::new(json!({
        "projectId": project.id,
        "summary": summary,
        "stats": stats,
    }))
    .title(projects::project_title(project));
    if again {
        outcome = tell_again(outcome, lang, summary);
    } else if summary.count == 0 && !summary.cancelled {
        outcome = outcome.line(
            Mark::Ok,
            lang.tr(
                "Il ne reste rien à traduire.",
                "Nothing is left to translate.",
            ),
        );
    } else {
        outcome = outcome.marks(tally(
            lang,
            summary.translated,
            summary.needs_review,
            summary.failed,
        ));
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

/// Results of lines translated again: a failed one kept its translation.
fn tell_again(outcome: Outcome, lang: Lang, summary: &RunSummary) -> Outcome {
    let (redone, kept) = (summary.translated, summary.failed);
    if redone + kept == 0 {
        let text = lang.tr(
            "Aucune ligne à retraduire pour ce nom.",
            "No line to translate again for this name.",
        );
        return outcome.line(Mark::Ok, text);
    }
    let lines = lang.count(
        redone,
        ("ligne retraduite", "lignes retraduites"),
        ("line translated again", "lines translated again"),
    );
    let outcome = outcome.line(Mark::Ok, format!("{lines}."));
    if kept == 0 {
        return outcome;
    }
    let lines = lang.lines(kept);
    outcome.line(
        Mark::Warn,
        lang.tr(
            format!("{lines} sans meilleure réponse du modèle : l'ancienne traduction est gardée."),
            format!("{lines} without a better answer of the model: the old translation is kept."),
        ),
    )
}

/// Results of a run, on one line. A failed segment is left untranslated.
fn tally(lang: Lang, translated: usize, to_review: usize, failed: usize) -> Vec<(Mark, String)> {
    let count = |count, fr, en| lang.count(count, fr, (en, en));
    let mut marks = vec![(
        Mark::Ok,
        count(translated, ("traduite", "traduites"), "translated"),
    )];
    if to_review > 0 {
        let text = count(to_review, ("à revoir", "à revoir"), "to review");
        marks.push((Mark::Warn, text));
    }
    if failed > 0 {
        let text = count(failed, ("en échec", "en échec"), "failed");
        marks.push((Mark::Fail, text));
    }
    marks
}

/// Follows a run: writes its state for the other programs, and tells the user.
struct Reporter {
    ui: Ui,
    status: RunStatusWriter,
    meter: Meter,
    title: String,
    model: String,
    progress: Mutex<Progress>,
}

struct Progress {
    started: Instant,
    done: usize,
    total: usize,
    /// Status of each line, as last written.
    results: HashMap<String, String>,
    file: String,
    /// Seconds left in the rest under way.
    resting: Option<u64>,
}

impl Reporter {
    fn new(
        context: &Context,
        state: &AppState,
        project: &Project,
        config: &ProviderConfig,
    ) -> Self {
        let lang = context.lang();
        let (model, url, size) = (&config.model, &config.url, config.effective_batch_size());
        let lines = lang.lines(size);
        Self {
            ui: context.ui.clone(),
            status: RunStatusWriter::new(
                &state.data_dir,
                &project.id,
                &config.provider_id,
                &config.model,
            ),
            meter: Meter::new(
                &context.ui,
                &lang.tr("Traduction", "Translation"),
                LINE_INTERVAL,
            ),
            title: projects::project_title(project),
            model: lang.tr(
                format!(
                    "{model} ({}, {url}), {lines} par requête au plus",
                    config.provider_id
                ),
                format!(
                    "{model} ({}, {url}), {lines} per request at most",
                    config.provider_id
                ),
            ),
            progress: Mutex::new(Progress {
                started: Instant::now(),
                done: 0,
                total: 0,
                results: HashMap::new(),
                file: String::new(),
                resting: None,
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
        self.ui.notice_block(Block::Title(self.title.clone()));
        self.ui.notice_block(Block::Fields(vec![
            (lang.tr("Modèle", "Model"), self.model.clone()),
            (
                lang.tr("À traduire", "To translate"),
                lang.number(total as i64),
            ),
        ]));
        if !self.meter.is_drawn() {
            self.ui.notice(&format!("  {}", stop_hint(lang)));
        }
        self.show();
    }

    /// Bring the bar up to date, or print a line if it is time to.
    fn show(&self) {
        let progress = self.progress();
        self.meter.show(
            progress.done,
            progress.total,
            || self.details(&progress),
            || format!("  {}", progress_line(self.ui.lang, &progress)),
        );
    }

    /// What goes under the bar.
    fn details(&self, progress: &Progress) -> String {
        let lang = self.ui.lang;
        let mut fields = vec![(lang.tr("Lignes", "Lines"), counts(lang, progress))];
        if !progress.file.is_empty() {
            fields.push((lang.tr("Fichier", "File"), progress.file.clone()));
        }
        if let Some(secs) = progress.resting {
            fields.push((
                lang.tr("Pause", "Rest"),
                lang.tr(
                    format!("encore {}", duration(Duration::from_secs(secs))),
                    format!("{} left", duration(Duration::from_secs(secs))),
                ),
            ));
        } else if let Some(left) = progress.remaining() {
            fields.push((
                lang.tr("Temps restant", "Time left"),
                lang.tr(
                    format!("environ {}", duration(left)),
                    format!("about {}", duration(left)),
                ),
            ));
        }
        let count = |wanted: &str| {
            let results = progress.results.values();
            results.filter(|status| *status == wanted).count()
        };
        let (translated, to_review) = (count("translated"), count("needs_review"));
        let mut blocks = vec![Block::Fields(fields), Block::Raw("\n".into())];
        blocks.push(Block::Marks(tally(lang, translated, to_review, 0)));
        blocks.push(Block::Raw(format!("\n  {}", stop_hint(lang))));
        self.ui.render_notice(&blocks)
    }

    fn moved(&self, done: usize, total: usize) {
        self.status.update(|status| {
            status.done = done;
            status.total = total;
            status.state = RunState::Running;
        });
        {
            let mut progress = self.progress();
            progress.done = done;
            progress.total = total;
            progress.resting = None;
        }
        self.show();
    }

    fn cooling(&self, remaining_secs: u64) {
        // The last second said is 0: the work goes on.
        let resting = (remaining_secs > 0).then_some(remaining_secs);
        let first = resting.is_some() && self.progress().resting.is_none();
        self.progress().resting = resting;
        self.status.update(|status| {
            status.state = if resting.is_some() {
                RunState::Cooling
            } else {
                RunState::Running
            };
        });
        if self.meter.is_drawn() {
            self.show();
        } else if first {
            let minutes = remaining_secs.div_ceil(60);
            self.ui.notice(&self.ui.lang.tr(
                format!("  Pause de {minutes} min pour ménager la machine."),
                format!("  Resting for {minutes} min to spare the machine."),
            ));
        }
    }
}

impl Progress {
    fn remaining(&self) -> Option<Duration> {
        remaining(self.started.elapsed(), self.done, self.total)
    }
}

fn stop_hint(lang: Lang) -> String {
    lang.tr("Ctrl+C : arrêter proprement", "Ctrl+C: stop cleanly")
}

fn counts(lang: Lang, progress: &Progress) -> String {
    let number = |value: usize| lang.number(value as i64);
    format!("{} / {}", number(progress.done), number(progress.total))
}

/// `1 240 / 8 000 (15 %), environ 1 h 10 restantes`.
fn progress_line(lang: Lang, progress: &Progress) -> String {
    let percent = (progress.done * 100)
        .checked_div(progress.total)
        .unwrap_or(100);
    let counts = format!("{} ({percent} %)", counts(lang, progress));
    match progress.remaining().map(duration) {
        Some(left) => lang.tr(
            format!("{counts}, environ {left} restantes"),
            format!("{counts}, about {left} left"),
        ),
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
            RunEvent::Completed(summary) => {
                self.meter.clear();
                self.status.finish(if summary.cancelled {
                    RunState::Cancelled
                } else {
                    RunState::Completed
                });
            }
            // The error itself is the answer of the command.
            RunEvent::Error(_) => {
                self.meter.clear();
                self.status.finish(RunState::Failed);
            }
            RunEvent::SegmentsUpdated(updates) => {
                let mut progress = self.progress();
                for update in updates {
                    progress.results.insert(update.id, update.status);
                }
            }
            RunEvent::Metrics(_) | RunEvent::PipelineMetrics(_) => {}
        }
    }

    fn file_started(&self, file_name: &str) {
        self.status
            .update(|status| status.file = Some(file_name.to_string()));
        self.progress().file = file_name.to_string();
        if self.meter.is_drawn() {
            self.show();
        }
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
