//! Tauri commands for LLM translation and provider discovery.

use crate::db::project_context::ProjectContext;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use tauri::Manager;

use crate::{
    commands::run_events::AppRunEvents,
    core::{manifest, project_lock::ProjectLock, terminology::renamed::outdated_lines},
    domain::types::{ProviderConfig, SourceFile},
    llm::{
        pipeline::{self, PipelineError},
        progress::{LlmErrorPayload, RunEvent, RunEvents, RunSummary},
        provider::{
            LlmProvider, OpenAiCompatibleProvider, PromptContextPolicy, TranslationContext,
        },
    },
    state::AppState,
};

/// Segments a "translate the rest" run picks up: never translated, emptied,
/// or left by versions before R1 with the source copied as a `needs_review`
/// target (provider failures used to be stored that way).
pub(crate) const RESUMABLE_SEGMENT: &str = "(status = 'untranslated' OR target_text = '' \
     OR (status = 'needs_review' AND target_text = source_text))";

/// Ask the running translation to stop before its next batch.
#[tauri::command]
pub async fn cancel_translation(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.translation_cancel.store(true, Ordering::SeqCst);
    Ok(())
}

/// Start-up check of a run: an unreachable provider stops it before its first
/// segment.
async fn check_provider(
    provider: &OpenAiCompatibleProvider,
    url: &str,
) -> Result<(), PipelineError> {
    provider
        .health_check()
        .await
        .map_err(|error| PipelineError::ProviderUnavailable {
            message: format!("{url} : {error}"),
            processed: 0,
        })
}

/// Projects of the segments a run is asked for: those of `ids`, else that of
/// `file_id`. One in practice.
async fn projects_of(
    db: &sqlx::SqlitePool,
    ids: &[String],
    file_id: Option<&str>,
) -> Result<Vec<String>, sqlx::Error> {
    if ids.is_empty() {
        return sqlx::query_scalar("SELECT project_id FROM source_files WHERE id = ?")
            .bind(file_id)
            .fetch_all(db)
            .await;
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let query = format!(
        "SELECT DISTINCT sf.project_id FROM segments s \
         JOIN source_files sf ON sf.id = s.source_file_id \
         WHERE s.id IN ({placeholders}) ORDER BY sf.project_id"
    );
    let mut query = sqlx::query_scalar(&query);
    for id in ids {
        query = query.bind(id);
    }
    query.fetch_all(db).await
}

/// Launch a batch LLM translation in a background task (non-blocking).
///
/// If `ids` is non-empty, translates exactly those segments.
/// If `ids` is empty and `file_id` is provided, translates all untranslated
/// segments in that file (status = 'untranslated').
///
/// Spawns a `tokio::spawn` task and emits `h2s://llm/started` immediately,
/// then `h2s://llm/progress` per batch.
#[tauri::command]
pub async fn translate_segments(
    ids: Vec<String>,
    file_id: Option<String>,
    provider_config: ProviderConfig,
    state: tauri::State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    // Before the lines are listed: another run could be translating them.
    let mut locks = Vec::new();
    for project_id in projects_of(&state.db, &ids, file_id.as_deref())
        .await
        .map_err(|error| error.to_string())?
    {
        locks.push(
            ProjectLock::acquire(&state.data_dir, &project_id)
                .await
                .map_err(|error| error.to_string())?,
        );
    }

    // Fetch (id, source_text) pairs — either from explicit ids or from file
    let pairs: Vec<(String, String)> = if !ids.is_empty() {
        let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        let query = format!("SELECT id, source_text FROM segments WHERE id IN ({placeholders})");
        let mut q = sqlx::query_as::<_, (String, String)>(&query);
        for id in &ids {
            q = q.bind(id);
        }
        q.fetch_all(&state.db).await.map_err(|e| e.to_string())?
    } else if let Some(ref fid) = file_id {
        sqlx::query_as::<_, (String, String)>(&format!(
            "SELECT id, source_text FROM segments \
             WHERE source_file_id = ? AND {RESUMABLE_SEGMENT} ORDER BY rowid"
        ))
        .bind(fid)
        .fetch_all(&state.db)
        .await
        .map_err(|e| e.to_string())?
    } else {
        return Ok(());
    };

    if pairs.is_empty() {
        drop(locks);
        AppRunEvents(app).emit(RunEvent::Completed(RunSummary::default()));
        return Ok(());
    }

    let count = pairs.len();
    let events = AppRunEvents(app);
    events.emit(RunEvent::Started { count });

    let db = state.db.clone();
    let cancel = state.translation_cancel.clone();
    cancel.store(false, Ordering::SeqCst);
    let translation_start = std::time::Instant::now();

    tokio::spawn(async move {
        let provider = OpenAiCompatibleProvider::new_for_preset(
            &provider_config.provider_id,
            &provider_config.url,
            &provider_config.model,
            provider_config.api_key.as_deref(),
            std::time::Duration::from_secs(180),
        );

        if let Err(error) = check_provider(&provider, &provider_config.url).await {
            drop(locks);
            events.emit(RunEvent::Error(LlmErrorPayload::from_run_error(
                &error, count,
            )));
            return;
        }

        // Resolve project metadata once; terminology is resolved later for
        // each exact provider request from segment occurrences.
        let mut resolved_project_id: Option<String> = None;
        let mut project_engine = "mv_mz".to_string();
        let mut source_lang = "ja".to_string();
        let mut target_lang = "fr".to_string();
        if let Some((first_id, _)) = pairs.first() {
            let row = sqlx::query_as::<_, (String, String, String, String)>(
                "SELECT sf.project_id, p.engine, \
                        COALESCE(p.source_language, 'ja'), \
                        COALESCE(p.target_language, 'en') FROM segments s \
                 JOIN source_files sf ON s.source_file_id = sf.id \
                 JOIN projects p ON p.id = sf.project_id \
                 WHERE s.id = ? LIMIT 1",
            )
            .bind(first_id)
            .fetch_optional(&db)
            .await
            .ok()
            .flatten();
            if let Some((project_id, engine, project_source_lang, project_target_lang)) = row {
                resolved_project_id = Some(project_id);
                project_engine = engine;
                source_lang = project_source_lang;
                target_lang = project_target_lang;
            }
        }

        let context = TranslationContext {
            source_lang,
            target_lang,
            terminology_hints: vec![],
            engine: project_engine,
            batch_size: provider_config.effective_batch_size(),
            batch_delay_ms: provider_config.batch_delay_ms(),
            prompt_context_policy: PromptContextPolicy::EngineOwned,
            segment_contexts: vec![],
        };

        let outcome =
            pipeline::run(pairs, &provider, context, &db, &events, None, None, &cancel).await;
        if let Some(ref pid) = resolved_project_id {
            manifest::refresh_stats(&db, pid).await;
        }
        match outcome {
            Ok(outcome) => {
                // Persist per-file translation duration when a whole file was translated
                if let (Some(ref fid), false) = (&file_id, outcome.cancelled) {
                    let elapsed = translation_start.elapsed().as_secs() as i64;
                    let _ =
                        sqlx::query("UPDATE source_files SET translation_secs = ? WHERE id = ?")
                            .bind(elapsed)
                            .bind(fid)
                            .execute(&db)
                            .await;
                }
                let mut summary = RunSummary::default();
                summary.add(&outcome.results);
                summary.repaired = outcome.repaired;
                summary.cancelled = outcome.cancelled;
                drop(locks);
                events.emit(RunEvent::Completed(summary));
            }
            Err(error) => {
                drop(locks);
                events.emit(RunEvent::Error(LlmErrorPayload::from_run_error(
                    &error, count,
                )));
            }
        }
    });

    Ok(())
}

/// Automatic rest of a long run, to spare the machine that hosts the model.
#[derive(Debug, Clone, Copy)]
pub struct CooldownSettings {
    /// Working time before a rest.
    pub threshold_secs: u64,
    /// Length of a rest; 0 disables it.
    pub duration_secs: u64,
}

/// The lines of a run.
enum Work {
    /// Everything left, or only a number of lines when the caller asked for
    /// fewer than the project has left.
    Left { limit: Option<usize> },
    /// These ones, already translated, with their present translation.
    Again(HashMap<String, String>),
}

/// A "translate all" run announced to its listener but not executed yet.
struct ProjectRun {
    project_id: String,
    files: Vec<SourceFile>,
    /// Segments to translate, as announced.
    total: usize,
    work: Work,
    /// Held until the run ends, just before its end is reported.
    lock: ProjectLock,
}

/// List the work of the project held by `lock` and announce it. `None`: nothing is left to translate, and
/// the empty summary was already emitted.
async fn start_project_run(
    state: &AppState,
    lock: ProjectLock,
    project_id: &str,
    work: Work,
    events: &dyn RunEvents,
) -> Result<Option<ProjectRun>, sqlx::Error> {
    let files = sqlx::query_as::<_, SourceFile>(
        "SELECT id, project_id, file_name, file_path, file_type, translation_secs \
         FROM source_files WHERE project_id = ? ORDER BY file_name",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;

    let total = match &work {
        Work::Left { limit } => {
            let pending: i64 = sqlx::query_scalar(&format!(
                "SELECT COUNT(*) FROM segments \
                 WHERE source_file_id IN (SELECT id FROM source_files WHERE project_id = ?) \
                   AND {RESUMABLE_SEGMENT}"
            ))
            .bind(project_id)
            .fetch_one(&state.db)
            .await?;
            let pending = pending as usize;
            limit.map_or(pending, |limit| limit.min(pending))
        }
        Work::Again(lines) => lines.len(),
    };

    if total == 0 {
        drop(lock);
        events.emit(RunEvent::Completed(RunSummary::default()));
        return Ok(None);
    }
    events.emit(RunEvent::Started { count: total });
    state.translation_cancel.store(false, Ordering::SeqCst);
    Ok(Some(ProjectRun {
        project_id: project_id.to_string(),
        files,
        total,
        work,
        lock,
    }))
}

/// Execute an announced run to its end, whose outcome is both emitted and
/// returned.
async fn finish_project_run(
    state: &AppState,
    run: ProjectRun,
    config: &ProviderConfig,
    cooldown: CooldownSettings,
    events: &dyn RunEvents,
) -> Result<RunSummary, PipelineError> {
    let outcome = translate_project_files(state, &run, config, cooldown, events).await;
    let ProjectRun { total, lock, .. } = run;
    drop(lock);
    match &outcome {
        Ok(summary) => events.emit(RunEvent::Completed(summary.clone())),
        Err(error) => events.emit(RunEvent::Error(LlmErrorPayload::from_run_error(
            error, total,
        ))),
    }
    outcome
}

/// The files of `run`, one after the other.
async fn translate_project_files(
    state: &AppState,
    run: &ProjectRun,
    config: &ProviderConfig,
    cooldown: CooldownSettings,
    events: &dyn RunEvents,
) -> Result<RunSummary, PipelineError> {
    let db = &state.db;
    let cancel = &state.translation_cancel;
    let provider = OpenAiCompatibleProvider::new_for_preset(
        &config.provider_id,
        &config.url,
        &config.model,
        config.api_key.as_deref(),
        std::time::Duration::from_secs(180),
    );
    check_provider(&provider, &config.url).await?;

    let mut cooldown =
        pipeline::CooldownState::new(cooldown.threshold_secs, cooldown.duration_secs);

    let (project_engine, source_lang, target_lang) = ProjectContext::load(db, &run.project_id)
        .await
        .map(|project| {
            (
                project.engine_name,
                project.source_language,
                project.target_language,
            )
        })
        .unwrap_or_else(|_| ("mv_mz".to_string(), "ja".to_string(), "fr".to_string()));

    let mut done_offset: usize = 0;
    let (mut remaining, again) = match &run.work {
        Work::Left { limit } => (*limit, None),
        Work::Again(lines) => (None, Some(lines)),
    };
    let mut summary = RunSummary::default();

    for file in &run.files {
        if remaining == Some(0) {
            break;
        }
        if cancel.load(Ordering::SeqCst) {
            summary.cancelled = true;
            break;
        }
        let wanted = if again.is_some() {
            "TRUE"
        } else {
            RESUMABLE_SEGMENT
        };
        let mut pairs: Vec<(String, String)> = sqlx::query_as(&format!(
            "SELECT id, source_text FROM segments \
             WHERE source_file_id = ? AND {wanted} ORDER BY rowid"
        ))
        .bind(&file.id)
        .fetch_all(db)
        .await
        .map_err(|error| PipelineError::Database(error.to_string()))?;
        if let Some(lines) = again {
            pairs.retain(|(id, _)| lines.contains_key(id));
        }

        // A file cut short by the limit, or done again in part, has no
        // meaningful duration.
        let partial = again.is_some() || remaining.is_some_and(|left| pairs.len() > left);
        if let Some(left) = remaining {
            pairs.truncate(left);
        }
        if pairs.is_empty() {
            continue;
        }

        events.file_started(&file.file_name);
        let context = TranslationContext {
            source_lang: source_lang.clone(),
            target_lang: target_lang.clone(),
            terminology_hints: vec![],
            engine: project_engine.clone(),
            batch_size: config.effective_batch_size(),
            batch_delay_ms: config.batch_delay_ms(),
            prompt_context_policy: PromptContextPolicy::EngineOwned,
            segment_contexts: vec![],
        };

        let translation_start = std::time::Instant::now();
        let pair_count = pairs.len();

        let progress = Some((done_offset, run.total));
        let rest = Some(&mut cooldown);
        let outcome = match again {
            Some(lines) => {
                pipeline::rerun(
                    pairs, lines, &provider, context, db, events, rest, progress, cancel,
                )
                .await
            }
            None => {
                pipeline::run(
                    pairs, &provider, context, db, events, rest, progress, cancel,
                )
                .await
            }
        };
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(error) => {
                manifest::refresh_stats(db, &run.project_id).await;
                return Err(error);
            }
        };
        summary.add(&outcome.results);
        summary.repaired += outcome.repaired;
        if outcome.cancelled {
            summary.cancelled = true;
            break;
        }
        done_offset += pair_count;
        remaining = remaining.map(|left| left - pair_count);
        if !partial {
            // Update per-file translation duration
            let elapsed = translation_start.elapsed().as_secs() as i64;
            let _ = sqlx::query("UPDATE source_files SET translation_secs = ? WHERE id = ?")
                .bind(elapsed)
                .bind(&file.id)
                .execute(db)
                .await;
        }
    }

    // Update manifest stats once at the end
    manifest::refresh_stats(db, &run.project_id).await;
    Ok(summary)
}

/// Translate everything left in a project, or only `limit` segments, and
/// wait for the end. Works without Tauri.
///
/// Takes the project lock, before the cancel request of an earlier run is
/// cleared: a refused run must not revive the one it met.
///
/// The run is reported to `events` as it goes. An error before `Started` (the
/// project could not be read) is only returned; later ones are also emitted.
/// `translation_cancel` stops it before the next batch: that is a normal end,
/// with `cancelled` set.
pub async fn translate_all_core(
    state: &AppState,
    project_id: &str,
    config: &ProviderConfig,
    cooldown: CooldownSettings,
    limit: Option<usize>,
    events: &dyn RunEvents,
) -> Result<RunSummary, PipelineError> {
    let lock = ProjectLock::acquire(&state.data_dir, project_id).await?;
    let work = Work::Left { limit };
    match start_project_run(state, lock, project_id, work, events)
        .await
        .map_err(|error| PipelineError::Database(error.to_string()))?
    {
        Some(run) => finish_project_run(state, run, config, cooldown, events).await,
        None => Ok(RunSummary::default()),
    }
}

/// Translate again the lines that hold the term `entry_id` without its
/// translation, as [`translate_all_core`] does for the rest. Those that a
/// person may have written are left out, see [`outdated_lines`]. In the
/// summary, a `failed` line kept the translation it had.
pub async fn translate_renamed_core(
    state: &AppState,
    project_id: &str,
    entry_id: &str,
    config: &ProviderConfig,
    cooldown: CooldownSettings,
    events: &dyn RunEvents,
) -> Result<RunSummary, PipelineError> {
    let database = |error: String| PipelineError::Database(error);
    let lock = ProjectLock::acquire(&state.data_dir, project_id).await?;
    let outdated = outdated_lines(&state.db, project_id, entry_id)
        .await
        .map_err(|error| database(error.to_string()))?;
    let lines = outdated.lines.into_iter();
    let work = Work::Again(lines.map(|line| (line.id, line.target)).collect());
    match start_project_run(state, lock, project_id, work, events)
        .await
        .map_err(|error| database(error.to_string()))?
    {
        Some(run) => finish_project_run(state, run, config, cooldown, events).await,
        None => Ok(RunSummary::default()),
    }
}

/// Translate all untranslated segments across all files in a project, sequentially.
///
/// After each batch, if `cooldown_threshold_secs` have elapsed since the last
/// cooldown (or since start), the task sleeps for `cooldown_duration_secs` and
/// emits one `h2s://llm/cooling { remainingSecs }` event per second so the
/// frontend can display a countdown.
///
/// Returns once the run is announced; it goes on in a background task.
#[tauri::command]
pub async fn translate_all_segments(
    project_id: String,
    provider_config: ProviderConfig,
    cooldown_threshold_secs: u64,
    cooldown_duration_secs: u64,
    state: tauri::State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let events = AppRunEvents(app.clone());
    let lock = ProjectLock::acquire(&state.data_dir, &project_id)
        .await
        .map_err(|error| error.to_string())?;
    let Some(run) = start_project_run(
        &state,
        lock,
        &project_id,
        Work::Left { limit: None },
        &events,
    )
    .await
    .map_err(|error| error.to_string())?
    else {
        return Ok(());
    };
    let cooldown = CooldownSettings {
        threshold_secs: cooldown_threshold_secs,
        duration_secs: cooldown_duration_secs,
    };

    tokio::spawn(async move {
        let state = app.state::<AppState>();
        // The outcome was emitted: nobody waits for it here.
        let _ = finish_project_run(&state, run, &provider_config, cooldown, &events).await;
    });

    Ok(())
}

/// Fetch the models exposed by an OpenAI-compatible provider.
#[tauri::command]
pub async fn get_provider_models(provider_config: ProviderConfig) -> Result<Vec<String>, String> {
    let provider = OpenAiCompatibleProvider::new_for_preset(
        &provider_config.provider_id,
        &provider_config.url,
        &provider_config.model,
        provider_config.api_key.as_deref(),
        std::time::Duration::from_secs(10),
    );
    provider
        .list_models()
        .await
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    use httpmock::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::core::project_lock::ProjectLock;
    use crate::domain::types::ResourceProfile;

    /// Echoes a translation per source line and counts the requests.
    fn fake_provider(server: &MockServer) -> httpmock::Mock<'_> {
        server.mock(|when, then| {
            when.method(GET).path("/v1/models");
            then.status(200)
                .json_body(json!({ "data": [{ "id": "test-model" }] }));
        });
        server.mock(|when, then| {
            when.method(POST).path("/v1/chat/completions");
            then.status(200).json_body(json!({
                "choices": [{ "message": { "content": "[1] Sword" } }]
            }));
        })
    }

    fn config(server: &MockServer) -> ProviderConfig {
        ProviderConfig {
            provider_id: "custom".into(),
            url: server.base_url(),
            model: "test-model".into(),
            api_key: None,
            batch_size: 1,
            resource_profile: ResourceProfile::Fast,
        }
    }

    const NO_REST: CooldownSettings = CooldownSettings {
        threshold_secs: 3600,
        duration_secs: 0,
    };

    const PROJECT: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";

    /// Two files, `Map001` with three lines and `Map002` with two.
    async fn state_with_five_segments() -> (AppState, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::pool::init(dir.path().join("test.db").to_str().unwrap())
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO projects (id, name, engine, game_path, source_language, target_language) \
             VALUES (?, 'P', 'mv_mz', '/nonexistent', 'ja', 'en')",
        )
        .bind(PROJECT)
        .execute(&db)
        .await
        .unwrap();
        for (file, sources) in [("f1", &["剣", "盾", "槍"][..]), ("f2", &["弓", "斧"][..])] {
            sqlx::query(
                "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
                 VALUES (?, ?, ?, '/nonexistent', 'map')",
            )
            .bind(file)
            .bind(PROJECT)
            .bind(file)
            .execute(&db)
            .await
            .unwrap();
            for source in sources {
                sqlx::query(
                    "INSERT INTO segments (id, source_file_id, json_key, source_text) \
                     VALUES (?, ?, ?, ?)",
                )
                .bind(source)
                .bind(file)
                .bind(format!("/{source}"))
                .bind(source)
                .execute(&db)
                .await
                .unwrap();
            }
        }
        let state = AppState::new(db, dir.path().to_path_buf()).unwrap();
        (state, dir)
    }

    async fn translated(state: &AppState) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM segments WHERE target_text != ''")
            .fetch_one(&state.db)
            .await
            .unwrap()
    }

    /// Records the run and optionally cancels it after its first progress.
    #[derive(Default)]
    struct Recorder {
        events: Mutex<Vec<RunEvent>>,
        cancel_after_first_batch: Option<Arc<AtomicBool>>,
    }

    impl RunEvents for Recorder {
        fn emit(&self, event: RunEvent) {
            if let (RunEvent::Progress(_), Some(cancel)) = (&event, &self.cancel_after_first_batch)
            {
                cancel.store(true, Ordering::SeqCst);
            }
            self.events.lock().unwrap().push(event);
        }
    }

    impl Recorder {
        fn progress(&self) -> Vec<(usize, usize)> {
            self.events
                .lock()
                .unwrap()
                .iter()
                .filter_map(|event| match event {
                    RunEvent::Progress(payload) => Some((payload.done, payload.total)),
                    _ => None,
                })
                .collect()
        }

        fn first_and_last(&self) -> (&'static str, &'static str) {
            let events = self.events.lock().unwrap();
            (events[0].name(), events[events.len() - 1].name())
        }
    }

    #[tokio::test]
    async fn translate_all_core_returns_the_summary() {
        let server = MockServer::start();
        let chat = fake_provider(&server);
        let (state, _dir) = state_with_five_segments().await;
        let events = Recorder::default();

        let summary = translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &events)
            .await
            .unwrap();

        assert_eq!((summary.count, summary.failed), (5, 0));
        assert!(!summary.cancelled);
        chat.assert_hits(5);
        assert_eq!(translated(&state).await, 5);
        assert_eq!(
            events.first_and_last(),
            ("h2s://llm/started", "h2s://llm/completed")
        );
        assert_eq!(events.progress(), [(1, 5), (2, 5), (3, 5), (4, 5), (5, 5)]);
        let timed: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM source_files WHERE translation_secs IS NOT NULL",
        )
        .fetch_one(&state.db)
        .await
        .unwrap();
        assert_eq!(timed, 2);
    }

    #[tokio::test]
    async fn translate_all_core_with_nothing_left_completes_without_a_provider() {
        let server = MockServer::start();
        let (state, _dir) = state_with_five_segments().await;
        sqlx::query("UPDATE segments SET target_text = 'x', status = 'translated'")
            .execute(&state.db)
            .await
            .unwrap();
        let events = Recorder::default();

        let summary = translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &events)
            .await
            .unwrap();

        assert_eq!(summary.count, 0);
        assert_eq!(events.events.lock().unwrap().len(), 1);
        assert_eq!(events.first_and_last().0, "h2s://llm/completed");
    }

    #[tokio::test]
    async fn limit_translates_only_n_segments() {
        let server = MockServer::start();
        let chat = fake_provider(&server);
        let (state, _dir) = state_with_five_segments().await;
        let events = Recorder::default();

        let summary =
            translate_all_core(&state, PROJECT, &config(&server), NO_REST, Some(4), &events)
                .await
                .unwrap();

        assert_eq!(summary.count, 4);
        assert!(!summary.cancelled);
        chat.assert_hits(4);
        assert_eq!(translated(&state).await, 4);
        assert_eq!(events.progress(), [(1, 4), (2, 4), (3, 4), (4, 4)]);
        // `f1` is complete, `f2` only half translated: no duration for it.
        let timed: Vec<String> =
            sqlx::query_scalar("SELECT id FROM source_files WHERE translation_secs IS NOT NULL")
                .fetch_all(&state.db)
                .await
                .unwrap();
        assert_eq!(timed, ["f1"]);
    }

    #[tokio::test]
    async fn cancelled_run_resumes_without_retranslating() {
        let server = MockServer::start();
        let chat = fake_provider(&server);
        let (state, _dir) = state_with_five_segments().await;
        let events = Recorder {
            cancel_after_first_batch: Some(state.translation_cancel.clone()),
            ..Recorder::default()
        };

        let first = translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &events)
            .await
            .unwrap();
        assert!(first.cancelled);
        assert_eq!(first.count, 1);
        assert_eq!(events.first_and_last().1, "h2s://llm/completed");
        assert_eq!(translated(&state).await, 1);

        let second = translate_all_core(
            &state,
            PROJECT,
            &config(&server),
            NO_REST,
            None,
            &Recorder::default(),
        )
        .await
        .unwrap();
        assert!(!second.cancelled);
        assert_eq!(second.count, 4);
        assert_eq!(translated(&state).await, 5);
        chat.assert_hits(5);
    }

    #[tokio::test]
    async fn a_run_is_refused_while_another_one_holds_the_project() {
        let server = MockServer::start();
        let (state, dir) = state_with_five_segments().await;
        let _other = ProjectLock::acquire(dir.path(), PROJECT).await.unwrap();
        state.translation_cancel.store(true, Ordering::SeqCst);
        let events = Recorder::default();

        let error = translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &events)
            .await
            .unwrap_err();

        assert!(error.to_string().starts_with("project_busy"), "{error}");
        assert!(events.events.lock().unwrap().is_empty());
        // The cancel request of the run in progress is not cleared.
        assert!(state.translation_cancel.load(Ordering::SeqCst));
    }

    /// Probes the project at each event of a run.
    struct LockProbe {
        data_dir: std::path::PathBuf,
        free: Mutex<Vec<(&'static str, bool)>>,
    }

    impl RunEvents for LockProbe {
        fn emit(&self, event: RunEvent) {
            let free = ProjectLock::for_edit(&self.data_dir, PROJECT).is_ok();
            self.free.lock().unwrap().push((event.name(), free));
        }
    }

    #[tokio::test]
    async fn a_run_holds_the_project_until_it_reports_its_end() {
        let server = MockServer::start();
        fake_provider(&server);
        let (state, dir) = state_with_five_segments().await;
        let probe = LockProbe {
            data_dir: dir.path().to_path_buf(),
            free: Mutex::default(),
        };

        translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &probe)
            .await
            .unwrap();

        for (name, free) in probe.free.lock().unwrap().iter() {
            assert_eq!(*free, *name == "h2s://llm/completed", "{name}");
        }
    }

    #[tokio::test]
    async fn unreachable_provider_stops_the_run_before_the_first_segment() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/v1/models");
            then.status(500);
        });
        let (state, _dir) = state_with_five_segments().await;
        let events = Recorder::default();

        let error = translate_all_core(&state, PROJECT, &config(&server), NO_REST, None, &events)
            .await
            .unwrap_err();

        let PipelineError::ProviderUnavailable { message, processed } = error else {
            panic!("unexpected error: {error}");
        };
        assert!(message.starts_with(&format!("{} : ", server.base_url())));
        assert_eq!(processed, 0);
        assert_eq!(events.first_and_last().1, "h2s://llm/error");
        assert_eq!(translated(&state).await, 0);
    }

    #[tokio::test]
    async fn resume_picks_untranslated_and_legacy_source_fallbacks_only() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let db = crate::db::pool::init(file.path().to_str().unwrap())
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO projects (id, name, engine, game_path) VALUES ('p', 'P', 'mv_mz', '/tmp')",
        )
        .execute(&db)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('f', 'p', 'Map001.json', '/tmp/Map001.json', 'map')",
        )
        .execute(&db)
        .await
        .unwrap();
        for (id, target, status) in [
            ("untranslated", "", "untranslated"),
            ("legacy-fallback", "剣", "needs_review"),
            ("real-review", "Swrod", "needs_review"),
            ("translated", "Sword", "translated"),
            ("reviewed", "Blade", "reviewed"),
        ] {
            sqlx::query(
                "INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, status) \
                 VALUES (?, 'f', ?, '剣', ?, ?)",
            )
            .bind(id)
            .bind(format!("/{id}"))
            .bind(target)
            .bind(status)
            .execute(&db)
            .await
            .unwrap();
        }

        let picked: Vec<String> = sqlx::query_scalar(&format!(
            "SELECT id FROM segments WHERE {RESUMABLE_SEGMENT} ORDER BY id"
        ))
        .fetch_all(&db)
        .await
        .unwrap();

        assert_eq!(picked, vec!["legacy-fallback", "untranslated"]);
    }
}
