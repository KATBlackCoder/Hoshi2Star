//! The lines of a project: list them, check them, correct them. Shared by the
//! app and the terminal.

use std::collections::HashMap;

use serde::Deserialize;
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use crate::{
    core::{
        manifest,
        project_lock::{LockError, ProjectLock},
        qa,
        terminology::resolver,
        text_fit, tm,
    },
    db::{json_list, pool, project_context::ProjectContext},
    domain::types::{Segment, SegmentSearchResult},
    engines::detector::Engine,
    engines::mv_mz::layout::message::is_fitted_segment,
    state::AppState,
};

/// Segments a "translate the rest" run picks up: never translated, emptied,
/// or left by versions before R1 with the source copied as a `needs_review`
/// target (provider failures used to be stored that way).
pub(crate) const RESUMABLE_SEGMENT: &str = "(status = 'untranslated' OR target_text = '' \
     OR (status = 'needs_review' AND target_text = source_text))";

/// LIKE pattern of the texts holding `text`, whose wildcards are escaped.
pub(crate) fn containing(text: &str) -> String {
    let escaped = text
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    format!("%{escaped}%")
}

/// Which lines [`list_project_segments`] returns; all of them by default.
#[derive(Debug, Default)]
pub struct SegmentFilter {
    pub status: Option<String>,
    /// Text found in the source or the translation.
    pub search: Option<String>,
    /// Only the lines of this file, by its identifier.
    pub file: Option<String>,
    /// Only these lines.
    pub ids: Option<Vec<String>>,
    /// Only the lines before this one in the game, which needs not be one of
    /// them; it is kept too if `true`.
    pub until: Option<(String, bool)>,
}

impl SegmentFilter {
    fn restrict(
        &self,
        query: &mut QueryBuilder<Sqlite>,
        project_id: &str,
    ) -> Result<(), sqlx::Error> {
        query
            .push(
                " FROM segments s JOIN source_files sf ON s.source_file_id = sf.id \
                 WHERE sf.project_id = ",
            )
            .push_bind(project_id.to_string());
        if let Some(status) = &self.status {
            query.push(" AND s.status = ").push_bind(status.clone());
        }
        if let Some(file) = &self.file {
            query.push(" AND sf.id = ").push_bind(file.clone());
        }
        if let Some(text) = &self.search {
            let pattern = containing(text);
            query
                .push(" AND (s.source_text LIKE ")
                .push_bind(pattern.clone())
                .push(r" ESCAPE '\' OR s.target_text LIKE ")
                .push_bind(pattern)
                .push(r" ESCAPE '\')");
        }
        if let Some(ids) = &self.ids {
            query
                .push(" AND s.id IN (SELECT value FROM json_each(")
                .push_bind(json_list(ids)?)
                .push("))");
        }
        if let Some((id, included)) = &self.until {
            query
                .push(" AND (sf.file_name, s.rowid) ")
                .push(if *included { "<=" } else { "<" })
                .push(
                    " (SELECT file.file_name, line.rowid FROM segments line \
                     JOIN source_files file ON line.source_file_id = file.id WHERE line.id = ",
                )
                .push_bind(id.clone())
                .push(")");
        }
        Ok(())
    }
}

/// One bind however many lines: SQLite limits their number.
/// The order of the game: file after file. Every list and every number of a
/// line follows it.
const GAME_ORDER: &str = " ORDER BY sf.file_name, s.rowid";

/// The lines of a project, in the order of the game.
pub async fn list_project_segments(
    pool: &SqlitePool,
    project_id: &str,
    filter: &SegmentFilter,
    limit: i64,
    offset: i64,
) -> Result<SegmentSearchResult, sqlx::Error> {
    let total = count_segments(pool, project_id, filter).await?;

    let mut items = QueryBuilder::new("SELECT s.*, sf.file_name");
    filter.restrict(&mut items, project_id)?;
    items
        .push(GAME_ORDER)
        .push(" LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);
    let items = items.build_query_as().fetch_all(pool).await?;
    Ok(SegmentSearchResult { items, total })
}

/// The identifiers of the lines [`list_project_segments`] returns, without a
/// limit and without their texts.
pub async fn segment_ids(
    pool: &SqlitePool,
    project_id: &str,
    filter: &SegmentFilter,
) -> Result<Vec<String>, sqlx::Error> {
    let mut query = QueryBuilder::new("SELECT s.id");
    filter.restrict(&mut query, project_id)?;
    query.push(GAME_ORDER);
    query.build_query_scalar().fetch_all(pool).await
}

/// How many lines [`list_project_segments`] finds, whatever its limit.
pub async fn count_segments(
    pool: &SqlitePool,
    project_id: &str,
    filter: &SegmentFilter,
) -> Result<i64, sqlx::Error> {
    let mut count = QueryBuilder::new("SELECT COUNT(*)");
    filter.restrict(&mut count, project_id)?;
    count.build_query_scalar().fetch_one(pool).await
}

/// The number of each of these lines: its place in the whole game, from 1.
pub async fn segment_numbers(
    pool: &SqlitePool,
    project_id: &str,
    ids: &[String],
) -> Result<HashMap<String, i64>, sqlx::Error> {
    // Counted on an index alone: the texts of the project are not read.
    let numbers: Vec<(String, i64)> = sqlx::query_as(
        "WITH places AS MATERIALIZED (\
             SELECT s.rowid AS line, ROW_NUMBER() OVER (ORDER BY sf.file_name, s.rowid) AS number \
             FROM source_files sf JOIN segments s ON s.source_file_id = sf.id \
             WHERE sf.project_id = ?) \
         SELECT s.id, places.number FROM places JOIN segments s ON s.rowid = places.line \
         WHERE places.line IN (SELECT rowid FROM segments \
                               WHERE id IN (SELECT value FROM json_each(?)))",
    )
    .bind(project_id)
    .bind(json_list(ids)?)
    .fetch_all(pool)
    .await?;
    Ok(numbers.into_iter().collect())
}

/// A file of a project and how many lines it holds.
#[derive(Debug, PartialEq, Eq, FromRow)]
pub struct FileLines {
    pub id: String,
    pub file_name: String,
    pub lines: i64,
}

/// The files of a project that hold lines, in the order of the game.
pub async fn files_with_lines(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<Vec<FileLines>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sf.id, sf.file_name, COUNT(*) AS lines \
         FROM source_files sf JOIN segments s ON s.source_file_id = sf.id \
         WHERE sf.project_id = ? GROUP BY sf.id ORDER BY sf.file_name, sf.id",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Testable core of `commands::qa::qa_check_segment` (no Tauri `State`). Best-effort:
/// terminology/engine lookups degrade to defaults on DB errors, never fail QA.
pub(crate) async fn check_segment_live(
    db: &SqlitePool,
    source_text: &str,
    target_text: &str,
    engine: Option<&str>,
    project_id: Option<&str>,
    segment_id: Option<&str>,
) -> qa::QaResult {
    let db_context = match project_id {
        Some(pid) => ProjectContext::load(db, pid).await.ok().map(|project| {
            (
                project.engine_name,
                project.source_language,
                project.target_language,
            )
        }),
        None => None,
    };

    let resolved_engine = engine
        .map(str::to_string)
        .or_else(|| db_context.as_ref().map(|value| value.0.clone()))
        .unwrap_or_else(|| "mv_mz".to_string());
    let source_language = db_context
        .as_ref()
        .map(|value| value.1.as_str())
        .unwrap_or("ja");
    let target_language = db_context
        .as_ref()
        .map(|value| value.2.as_str())
        .unwrap_or("fr");
    // Persisted kind/context select the segment's placeholder syntax
    // (`%n` templates); unknown for free-form checks without a segment.
    let segment_facts: Option<(String, Option<String>, String, String)> = match segment_id {
        Some(segment_id) => sqlx::query_as(
            "SELECT s.segment_kind, s.context_json, s.json_key, sf.file_name FROM segments s              JOIN source_files sf ON sf.id = s.source_file_id WHERE s.id = ?",
        )
        .bind(segment_id)
        .fetch_optional(db)
        .await
        .ok()
        .flatten(),
        None => None,
    };
    let terminology_rules = match segment_id {
        Some(segment_id) => {
            resolver::resolve_qa_rules_for_segments(db, &[segment_id.to_string()], target_language)
                .await
                .ok()
                .and_then(|mut rules| rules.remove(segment_id))
                .unwrap_or_default()
        }
        None => Vec::new(),
    };
    let mut result = qa::check_with_context(
        source_text,
        target_text,
        &terminology_rules,
        &resolved_engine,
        &qa::QaSemanticContext {
            source_language,
            target_language,
            segment_kind: segment_facts
                .as_ref()
                .map_or("unknown", |(kind, ..)| kind.as_str()),
            context_json: segment_facts
                .as_ref()
                .and_then(|(_, context, ..)| context.as_deref()),
            json_key: segment_facts
                .as_ref()
                .map(|(_, _, json_key, _)| json_key.as_str()),
            neighbor_sources: &[],
            neighbor_targets: &[],
        },
    );
    // Text fitting lays dialogue/descriptions out at export: their raw
    // line width does not matter.
    if let (Some(pid), Some((kind, _, key, file_name))) = (project_id, &segment_facts) {
        let resolved = Engine::from_db_str(&resolved_engine);
        if resolved == Some(Engine::MvMz) {
            let (dialogue, descriptions) = text_fit::enabled_kinds(db, pid).await;
            if is_fitted_segment(file_name, key, kind, dialogue, descriptions) {
                result.drop_line_width();
            }
        } else if resolved == Some(Engine::Wolf) {
            let (dialogue, _) = text_fit::enabled_kinds(db, pid).await;
            if dialogue && crate::engines::wolf::layout::is_fitted_key(key) {
                result.drop_line_width();
            }
        }
    }
    result
}

/// `commands::project::update_segment` without Tauri.
pub(crate) async fn update_segment_core(
    state: &AppState,
    id: String,
    target_text: String,
) -> Result<Segment, String> {
    match save(state, &id, &target_text, None).await {
        Ok((segment, _)) => Ok(segment),
        // Without an expected text, nothing can differ from it.
        Err(SaveError::Changed(_)) => Err(sqlx::Error::RowNotFound.to_string()),
        Err(SaveError::Failed(message)) => Err(message),
    }
}

/// What a correction may change in a line.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
struct LineState {
    target_text: String,
    status: String,
    qa_score: Option<i64>,
}

impl LineState {
    async fn read(
        id: &str,
        db: impl sqlx::SqliteExecutor<'_>,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as("SELECT target_text, status, qa_score FROM segments WHERE id = ?")
            .bind(id)
            .fetch_optional(db)
            .await
    }
}

/// A correction and what it replaced, to undo it (plan WB, WB-D11).
#[derive(Debug, Clone)]
pub struct Correction {
    pub segment_id: String,
    pub project_id: String,
    line_before: LineState,
    line_after: LineState,
    source_hash: String,
    lang_pair: String,
    memory_before: Option<tm::TmEntry>,
    memory_after: Option<tm::TmEntry>,
}

/// Why [`save`] wrote nothing.
enum SaveError {
    /// The line holds another text than the expected one.
    Changed(String),
    Failed(String),
}

impl From<sqlx::Error> for SaveError {
    fn from(error: sqlx::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

/// Write a translation and its entry of the translation memory, together.
/// With an `expected` text, only over that one.
async fn save(
    state: &AppState,
    id: &str,
    target_text: &str,
    expected: Option<&str>,
) -> Result<(Segment, Correction), SaveError> {
    let project_id: String = sqlx::query_scalar(
        "SELECT sf.project_id FROM segments s \
         JOIN source_files sf ON s.source_file_id = sf.id WHERE s.id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    // Held until the line is written: a run starting now waits for it.
    let edit = EditHold::take(state, &project_id).map_err(|error| match error {
        HoldError::Exporting => SaveError::Failed(format!(
            "{EXPORT_RUNNING}: this game is being exported; nothing was written"
        )),
        HoldError::Failed(message) => SaveError::Failed(message),
    })?;
    if edit.is_busy() {
        refuse_pending_segment(&state.db, id)
            .await
            .map_err(SaveError::Failed)?;
    }

    let mut tx = pool::begin_write(&state.db).await?;
    #[derive(sqlx::FromRow)]
    struct Facts {
        source_text: String,
        segment_kind: String,
        context_json: Option<String>,
        json_key: String,
        engine: String,
        source_language: String,
        target_language: String,
    }
    let facts: Facts = sqlx::query_as(
        "SELECT s.source_text, s.segment_kind, s.context_json, s.json_key, p.engine, \
                COALESCE(p.source_language, 'ja') AS source_language, \
                COALESCE(p.target_language, 'en') AS target_language \
             FROM segments s \
             JOIN source_files sf ON s.source_file_id = sf.id \
             JOIN projects p ON sf.project_id = p.id \
             WHERE s.id = ?",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let line_before = LineState::read(id, &mut *tx)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;

    let is_empty = target_text.trim().is_empty();
    let line_after = if is_empty {
        LineState {
            target_text: String::new(),
            status: "untranslated".to_string(),
            qa_score: None,
        }
    } else {
        // QA check — the project's engine plus the segment's own placeholder
        // syntax (System terms / plugin templates protect bare `%n`).
        let qa_result = qa::check_segment(
            &facts.source_text,
            target_text,
            &[],
            &facts.engine,
            &facts.segment_kind,
            facts.context_json.as_deref(),
            Some(facts.json_key.as_str()),
        );
        LineState {
            target_text: target_text.to_string(),
            status: "translated".to_string(),
            qa_score: Some(qa_result.score as i64),
        }
    };

    let written = write_line(id, &line_after, expected, &mut *tx).await?;
    if !written {
        return Err(SaveError::Changed(line_before.target_text));
    }

    let lang_pair = format!("{}-{}", facts.source_language, facts.target_language);
    let source_hash = tm::hash_source(&facts.source_text);
    let memory_before = tm::find(&source_hash, &lang_pair, &mut *tx).await?;
    // Best-effort: the line is saved even if the memory refuses the entry.
    if !is_empty {
        let _ = tm::insert(
            &facts.source_text,
            target_text,
            &facts.engine,
            &lang_pair,
            &mut *tx,
        )
        .await;
    }
    let memory_after = tm::find(&source_hash, &lang_pair, &mut *tx).await?;
    tx.commit().await?;
    drop(edit);

    // Update manifest stats (best-effort — indicative only, never blocks the command)
    manifest::refresh_stats(&state.db, &project_id).await;

    let correction = Correction {
        segment_id: id.to_string(),
        project_id,
        line_before,
        line_after,
        source_hash,
        lang_pair,
        memory_before,
        memory_after,
    };
    Ok((fetch_segment(id, &state.db).await?, correction))
}

/// Write what a line holds. The `expected` text is compared by the statement
/// that writes: false, and nothing written, when the line holds another one.
async fn write_line(
    id: &str,
    line: &LineState,
    expected: Option<&str>,
    db: impl sqlx::SqliteExecutor<'_>,
) -> Result<bool, sqlx::Error> {
    let written = sqlx::query(
        "UPDATE segments \
         SET target_text = ?1, status = ?2, qa_score = ?3, \
             updated_at = datetime('now') \
         WHERE id = ?4 AND (?5 IS NULL OR target_text = ?5)",
    )
    .bind(&line.target_text)
    .bind(&line.status)
    .bind(line.qa_score)
    .bind(id)
    .bind(expected)
    .execute(db)
    .await?;
    Ok(written.rows_affected() > 0)
}

async fn fetch_segment(id: &str, db: &SqlitePool) -> Result<Segment, sqlx::Error> {
    sqlx::query_as::<_, Segment>(
        "SELECT id, source_file_id, json_key, source_text, target_text, \
                segment_kind, scene_id, sequence_index, speaker, branch_path, \
                context_json, text_category, status, qa_score, created_at, updated_at \
         FROM segments WHERE id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await
}

/// Stable marker of an edit refused because a run will translate the line.
pub const SEGMENT_PENDING_IN_RUN: &str = "segment_pending_in_run";

/// Stable marker of an edit refused because an export has checked the lines
/// and is writing them.
pub const EXPORT_RUNNING: &str = "export_running";

/// What a correction holds while it writes.
struct EditHold {
    /// None if an operation has the project: only its translated lines can be
    /// corrected (CL-D9).
    project: Option<ProjectLock>,
    _export: ProjectLock,
}

/// Why nothing can be corrected in a project.
enum HoldError {
    Exporting,
    Failed(String),
}

impl EditHold {
    fn take(state: &AppState, project_id: &str) -> Result<Self, HoldError> {
        let failed = |error: LockError| HoldError::Failed(error.to_string());
        // First: the export of the terminal has the project too.
        let export = match ProjectLock::against_export(&state.data_dir, project_id) {
            Err(LockError::Busy) => return Err(HoldError::Exporting),
            held => held.map_err(failed)?,
        };
        let project = match ProjectLock::for_edit(&state.data_dir, project_id) {
            Err(LockError::Busy) => None,
            held => Some(held.map_err(failed)?),
        };
        Ok(Self {
            project,
            _export: export,
        })
    }

    fn is_busy(&self) -> bool {
        self.project.is_none()
    }
}

/// A new translation for one line; empty to remove it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentEdit {
    pub id: String,
    pub target: String,
    /// The text to replace: nothing is written over another one (WB-D6). None
    /// to write whatever the line holds. Never read from an input.
    #[serde(skip)]
    pub expected: Option<String>,
}

/// Why [`update_segments_core`] wrote nothing, but for `Failed`.
#[derive(Debug)]
pub enum EditRefusal {
    /// The same line twice: which one should win?
    Duplicates(Vec<String>),
    /// Not lines of this project.
    Unknown(Vec<String>),
    /// Lines a running operation is still going to write.
    Pending(Vec<String>),
    /// An export has checked the lines and is writing them.
    Exporting,
    /// This line no longer holds the expected text, but `target`.
    Changed { id: String, target: String },
    /// The database failed; the lines before this one may be written.
    Failed(String),
}

/// A line written by [`update_segments_core`] or [`correct_segment_core`].
#[derive(Debug)]
pub struct Corrected {
    pub segment: Segment,
    pub qa: qa::QaResult,
    pub correction: Correction,
}

/// Write several translations of one project, like [`update_segment_core`]
/// for each. Everything is checked before the first one is written. Returns
/// each line with its QA result, in the order given.
pub async fn update_segments_core(
    state: &AppState,
    project_id: &str,
    edits: Vec<SegmentEdit>,
) -> Result<Vec<Corrected>, EditRefusal> {
    let failed = |error: sqlx::Error| EditRefusal::Failed(error.to_string());
    let mut seen = std::collections::HashSet::new();
    let duplicates: Vec<String> = edits
        .iter()
        .filter(|edit| !seen.insert(edit.id.as_str()))
        .map(|edit| edit.id.clone())
        .collect();
    if !duplicates.is_empty() {
        return Err(EditRefusal::Duplicates(duplicates));
    }

    // Held until the last line is written: no run, no export starts in between.
    let hold = EditHold::take(state, project_id).map_err(|error| match error {
        HoldError::Exporting => EditRefusal::Exporting,
        HoldError::Failed(message) => EditRefusal::Failed(message),
    })?;
    let (mut unknown, mut pending) = (Vec::new(), Vec::new());
    for edit in &edits {
        let line: Option<bool> = sqlx::query_scalar(&format!(
            "SELECT {} FROM segments WHERE id = ? AND source_file_id IN \
               (SELECT id FROM source_files WHERE project_id = ?)",
            RESUMABLE_SEGMENT
        ))
        .bind(&edit.id)
        .bind(project_id)
        .fetch_optional(&state.db)
        .await
        .map_err(failed)?;
        match line {
            None => unknown.push(edit.id.clone()),
            Some(true) if hold.is_busy() => pending.push(edit.id.clone()),
            Some(_) => {}
        }
    }
    if !unknown.is_empty() {
        return Err(EditRefusal::Unknown(unknown));
    }
    if !pending.is_empty() {
        return Err(EditRefusal::Pending(pending));
    }

    let mut written = Vec::with_capacity(edits.len());
    for edit in edits {
        let (segment, correction) = save(state, &edit.id, &edit.target, edit.expected.as_deref())
            .await
            .map_err(|error| match error {
                SaveError::Changed(target) => EditRefusal::Changed {
                    id: edit.id.clone(),
                    target,
                },
                SaveError::Failed(message) => EditRefusal::Failed(message),
            })?;
        let qa = check_segment_live(
            &state.db,
            &segment.source_text,
            &segment.target_text,
            None,
            Some(project_id),
            Some(&segment.id),
        )
        .await;
        written.push(Corrected {
            segment,
            qa,
            correction,
        });
    }
    Ok(written)
}

/// Correct one line on a screen that showed `expected`: refused if the line
/// changed since. The line breaks of a screen become the ones of the game.
pub async fn correct_segment_core(
    state: &AppState,
    project_id: &str,
    id: &str,
    target: &str,
    expected: String,
) -> Result<Corrected, EditRefusal> {
    let failed = |error: sqlx::Error| EditRefusal::Failed(error.to_string());
    let source: Option<String> =
        sqlx::query_scalar("SELECT source_text FROM segments WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await
            .map_err(failed)?;
    let edit = SegmentEdit {
        id: id.to_string(),
        target: with_line_breaks_of(source.as_deref().unwrap_or_default(), target),
        expected: Some(expected),
    };
    let mut written = update_segments_core(state, project_id, vec![edit]).await?;
    written
        .pop()
        .ok_or_else(|| EditRefusal::Unknown(vec![id.to_string()]))
}

/// `text` with the line breaks of `source`, whichever it was typed with.
fn with_line_breaks_of(source: &str, text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    if source.contains("\r\n") {
        text.replace('\n', "\r\n")
    } else {
        text
    }
}

/// Why [`undo_correction_core`] changed nothing.
#[derive(Debug)]
pub enum UndoRefusal {
    /// The line was written again since, or is no longer there.
    LineChanged,
    /// The entry of the translation memory was written again since.
    MemoryChanged,
    /// A running operation is going to translate this line.
    Pending,
    /// An export has checked the lines and is writing them.
    Exporting,
    Failed(String),
}

impl From<sqlx::Error> for UndoRefusal {
    fn from(error: sqlx::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

/// Give back a line and the translation memory as they were before
/// `correction` (WB-D11). The memory gets its previous entry, or loses the new
/// one. The previous text of the line does not enter it: it may come from the
/// model, and the memory only holds what a person wrote.
pub async fn undo_correction_core(
    state: &AppState,
    correction: &Correction,
) -> Result<Segment, UndoRefusal> {
    let id = correction.segment_id.as_str();
    let edit = EditHold::take(state, &correction.project_id).map_err(|error| match error {
        HoldError::Exporting => UndoRefusal::Exporting,
        HoldError::Failed(message) => UndoRefusal::Failed(message),
    })?;
    if edit.is_busy() && is_pending(&state.db, id).await?.unwrap_or(false) {
        return Err(UndoRefusal::Pending);
    }

    // One transaction that writes from the start: what is compared here is
    // what is replaced.
    let mut tx = pool::begin_write(&state.db).await?;
    if LineState::read(id, &mut *tx).await?.as_ref() != Some(&correction.line_after) {
        return Err(UndoRefusal::LineChanged);
    }
    if correction.memory_before != correction.memory_after {
        let (hash, pair) = (&correction.source_hash, &correction.lang_pair);
        if tm::find(hash, pair, &mut *tx).await? != correction.memory_after {
            return Err(UndoRefusal::MemoryChanged);
        }
        tm::remove(hash, pair, &mut *tx).await?;
        if let Some(entry) = &correction.memory_before {
            tm::put_back(entry, &mut *tx).await?;
        }
    }
    write_line(id, &correction.line_before, None, &mut *tx).await?;
    tx.commit().await?;
    drop(edit);

    manifest::refresh_stats(&state.db, &correction.project_id).await;
    Ok(fetch_segment(id, &state.db).await?)
}

/// How many lines come before this one in [`list_project_segments`] without a
/// filter. None if it is not a line of this project.
pub async fn segment_place(
    pool: &SqlitePool,
    project_id: &str,
    id: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM segments s \
                 JOIN source_files sf ON s.source_file_id = sf.id \
                 WHERE sf.project_id = ?1 \
                   AND (sf.file_name, s.rowid) < (file.file_name, line.rowid)) \
         FROM segments line JOIN source_files file ON line.source_file_id = file.id \
         WHERE line.id = ?2 AND file.project_id = ?1",
    )
    .bind(project_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// The lines of a project whose status says that they have no translation, in
/// the order of the game. The export refuses the project as long as one is left.
pub async fn untranslated_ids(
    pool: &SqlitePool,
    project_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s.id FROM segments s JOIN source_files sf ON s.source_file_id = sf.id \
         WHERE sf.project_id = ? AND s.status = 'untranslated' \
         ORDER BY sf.file_name, s.rowid",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await
}

/// Whether a run picks this line up. None if it is not there.
async fn is_pending(db: &SqlitePool, id: &str) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(&format!(
        "SELECT {} FROM segments WHERE id = ?",
        RESUMABLE_SEGMENT
    ))
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Refuse a segment that a run picks up, by the run's own rule.
async fn refuse_pending_segment(db: &sqlx::SqlitePool, id: &str) -> Result<(), String> {
    let pending = is_pending(db, id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| sqlx::Error::RowNotFound.to_string())?;
    if pending {
        return Err(format!(
            "{SEGMENT_PENDING_IN_RUN}: an operation is running on this project and this line is \
             still waiting for its translation"
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::qa::QaError;

    /// Fresh migrated DB seeded with one project (`p1`, given engine) and one
    /// occurrence-scoped terminology rule 魔法使い → Mage (ja-en).
    async fn seeded_db(engine: &str) -> (SqlitePool, tempfile::NamedTempFile) {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let pool = crate::db::pool::init(tmp.path().to_str().unwrap())
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO projects (id, name, engine, game_path) VALUES ('p1','T',?,'/tmp')",
        )
        .bind(engine)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('f1','p1','Map001.json','/tmp/Map001.json','map'); \
             INSERT INTO segments (id, source_file_id, json_key, source_text, segment_kind) \
             VALUES ('s1','f1','/1','魔法使いが現れた','dialogue'); \
             INSERT INTO terminology_entries (\
                id, source_language, canonical_text, normalized_text, part_of_speech, \
                semantic_type, sense_key, status, origin, confidence\
             ) VALUES ('e1','ja','魔法使い','魔法使い','noun','general','','active','manual',1.0); \
             INSERT INTO terminology_occurrences (\
                entry_id, project_id, segment_id, surface_text, engine_kind, occurrence_count\
             ) VALUES ('e1','p1','s1','魔法使い','dialogue',1); \
             INSERT INTO terminology_translations (\
                id, entry_id, target_language, target_text, enforcement, confidence\
             ) VALUES ('t1','e1','en','Mage','preferred',1.0)",
        )
        .execute(&pool)
        .await
        .unwrap();
        (pool, tmp)
    }

    #[tokio::test]
    async fn test_live_qa_flags_terminology_mismatch() {
        let (db, _tmp) = seeded_db("mv_mz").await;

        let result = check_segment_live(
            &db,
            "魔法使いが現れた",
            "A wizard appeared",
            None,
            Some("p1"),
            Some("s1"),
        )
        .await;

        assert_eq!(result.score, 85);
        assert!(matches!(
            result.errors.as_slice(),
            [QaError::TerminologyMismatch { source_term, expected_targets, .. }]
                if source_term == "魔法使い" && expected_targets == &["Mage"]
        ));
    }

    #[tokio::test]
    async fn test_live_qa_terminology_respected_no_error() {
        let (db, _tmp) = seeded_db("mv_mz").await;

        let result = check_segment_live(
            &db,
            "魔法使いが現れた",
            "A Mage appeared",
            None,
            Some("p1"),
            Some("s1"),
        )
        .await;

        assert_eq!(result.score, 100);
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_live_qa_without_segment_id_skips_terminology() {
        let (db, _tmp) = seeded_db("mv_mz").await;

        let result = check_segment_live(
            &db,
            "魔法使いが現れた",
            "A wizard appeared",
            None,
            None,
            None,
        )
        .await;

        assert_eq!(result.score, 100);
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_live_qa_engine_resolved_from_project() {
        let (db, _tmp) = seeded_db("wolf").await;

        // 49 half-width units: over wolf's 520/13 = 40, under MV/MZ's 720/13 ≈ 55.
        let long_line = "A Mage appeared and it was a very long line here!";
        assert_eq!(long_line.len(), 49);

        // Engine resolved from projects.engine ('wolf') → line too long.
        let with_project = check_segment_live(
            &db,
            "魔法使いが現れた",
            long_line,
            None,
            Some("p1"),
            Some("s1"),
        )
        .await;
        assert!(with_project
            .errors
            .iter()
            .any(|e| matches!(e, QaError::LineTooLong { .. })));

        // Explicit param takes precedence over the DB engine → MV/MZ box, no error.
        let param_override = check_segment_live(
            &db,
            "魔法使いが現れた",
            long_line,
            Some("mv_mz"),
            Some("p1"),
            Some("s1"),
        )
        .await;
        assert!(param_override.errors.is_empty());

        // No project_id → mv_mz default, no error.
        let without_project =
            check_segment_live(&db, "魔法使いが現れた", long_line, None, None, None).await;
        assert!(without_project.errors.is_empty());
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

    /// A project with the line `s1`, 剣, and an installation around it.
    async fn world(
        target: &str,
        status: &str,
        score: Option<i64>,
    ) -> (AppState, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = crate::db::pool::init(path.to_str().unwrap()).await.unwrap();
        sqlx::query(
            "INSERT INTO projects (id, name, engine, game_path) VALUES ('p', 'P', 'mv_mz', '/none'); \
             INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('f', 'p', 'Map001.json', '/none/Map001.json', 'map')",
        )
        .execute(&db)
        .await
        .unwrap();
        for id in ["s1", "s2"] {
            sqlx::query(
                "INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, \
                                       status, qa_score) VALUES (?, 'f', ?, '剣', ?, ?, ?)",
            )
            .bind(id)
            .bind(format!("/{id}"))
            .bind(target)
            .bind(status)
            .bind(score)
            .execute(&db)
            .await
            .unwrap();
        }
        let state = AppState::new(db, dir.path().to_path_buf()).unwrap();
        (state, dir)
    }

    async fn line(state: &AppState, id: &str) -> LineState {
        LineState::read(id, &state.db).await.unwrap().unwrap()
    }

    async fn memory(state: &AppState) -> Vec<tm::TmEntry> {
        sqlx::query_as("SELECT * FROM tm_entries")
            .fetch_all(&state.db)
            .await
            .unwrap()
    }

    async fn correct(state: &AppState, id: &str, from: &str, to: &str) -> Corrected {
        correct_segment_core(state, "p", id, to, from.to_string())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_line_that_changed_is_not_overwritten() {
        let (state, _dir) = world("Sword", "translated", Some(100)).await;
        let refusal = correct_segment_core(&state, "p", "s1", "Blade", "Swrod".to_string())
            .await
            .unwrap_err();
        assert!(matches!(
            refusal,
            EditRefusal::Changed { id, target } if id == "s1" && target == "Sword"
        ));
        assert_eq!(line(&state, "s1").await.target_text, "Sword");
        assert!(memory(&state).await.is_empty(), "nor the memory");
        // The app and the terminal expect nothing.
        let saved = update_segment_core(&state, "s1".into(), "Blade".into()).await;
        assert_eq!(saved.unwrap().target_text, "Blade");
    }

    #[tokio::test]
    async fn of_two_corrections_at_once_only_one_is_written() {
        for _ in 0..10 {
            let (state, _dir) = world("Sword", "translated", None).await;
            let save =
                |to: &'static str| correct_segment_core(&state, "p", "s1", to, "Sword".to_string());
            let (one, two) = tokio::join!(save("Blade"), save("Saber"));
            let written = line(&state, "s1").await.target_text;
            let (kept, refused) = match (one, two) {
                (Ok(kept), Err(refused)) | (Err(refused), Ok(kept)) => (kept, refused),
                other => panic!("{other:?}"),
            };
            assert_eq!(kept.segment.target_text, written);
            assert!(matches!(
                refused,
                EditRefusal::Changed { target, .. } if target == written
            ));
            assert_eq!(memory(&state).await[0].target_text, written);
        }
    }

    #[tokio::test]
    async fn a_line_of_another_project_is_not_corrected() {
        let (state, _dir) = world("Sword", "translated", None).await;
        let refusal =
            correct_segment_core(&state, "other", "s1", "Blade", "Sword".to_string()).await;
        assert!(matches!(refusal, Err(EditRefusal::Unknown(_))));
        assert_eq!(line(&state, "s1").await.target_text, "Sword");
    }

    #[tokio::test]
    async fn undoing_a_correction_removes_its_new_entry_of_the_memory() {
        let (state, _dir) = world("Swrod", "needs_review", Some(60)).await;
        let before = line(&state, "s1").await;
        let corrected = correct(&state, "s1", "Swrod", "Sword").await;
        assert_eq!(corrected.segment.status, "translated");
        assert_eq!(memory(&state).await.len(), 1);

        let segment = undo_correction_core(&state, &corrected.correction)
            .await
            .unwrap();
        assert_eq!(segment.target_text, "Swrod");
        assert_eq!(line(&state, "s1").await, before);
        // What the model wrote does not pass for a correction made by hand.
        assert!(memory(&state).await.is_empty());
        // Once: the line is no longer the corrected one.
        assert!(matches!(
            undo_correction_core(&state, &corrected.correction).await,
            Err(UndoRefusal::LineChanged)
        ));
    }

    #[tokio::test]
    async fn undoing_a_correction_gives_back_the_previous_entry_of_the_memory() {
        let (state, _dir) = world("", "untranslated", None).await;
        correct(&state, "s2", "", "Blade").await;
        sqlx::query("UPDATE tm_entries SET created_at = '2020-01-01 00:00:00', confidence = 0.5")
            .execute(&state.db)
            .await
            .unwrap();
        let before = memory(&state).await;
        let corrected = correct(&state, "s1", "", "Sword").await;
        assert_eq!(memory(&state).await[0].target_text, "Sword");
        undo_correction_core(&state, &corrected.correction)
            .await
            .unwrap();
        assert_eq!(memory(&state).await, before);
        assert_eq!(line(&state, "s1").await.status, "untranslated");
        assert_eq!(line(&state, "s2").await.target_text, "Blade");
    }

    #[tokio::test]
    async fn a_correction_is_not_undone_over_a_later_change() {
        let (state, _dir) = world("Swrod", "translated", None).await;
        let corrected = correct(&state, "s1", "Swrod", "Sword").await;
        // The same text of the game elsewhere: its entry of the memory.
        correct(&state, "s2", "Swrod", "Blade").await;
        assert!(matches!(
            undo_correction_core(&state, &corrected.correction).await,
            Err(UndoRefusal::MemoryChanged)
        ));
        assert_eq!(line(&state, "s1").await.target_text, "Sword");
        assert_eq!(memory(&state).await[0].target_text, "Blade");

        let corrected = correct(&state, "s1", "Sword", "Saber").await;
        // The same text, but reviewed since.
        sqlx::query("UPDATE segments SET status = 'reviewed' WHERE id = 's1'")
            .execute(&state.db)
            .await
            .unwrap();
        assert!(matches!(
            undo_correction_core(&state, &corrected.correction).await,
            Err(UndoRefusal::LineChanged)
        ));
        assert_eq!(memory(&state).await[0].target_text, "Saber");
    }

    #[tokio::test]
    async fn a_removed_translation_comes_back_without_touching_the_memory() {
        let (state, _dir) = world("Sword", "reviewed", Some(100)).await;
        let corrected = correct(&state, "s1", "Sword", "  ").await;
        assert_eq!(corrected.segment.status, "untranslated");
        let segment = undo_correction_core(&state, &corrected.correction)
            .await
            .unwrap();
        assert_eq!(segment.status, "reviewed");
        assert!(memory(&state).await.is_empty());
    }

    #[tokio::test]
    async fn during_a_run_only_translated_lines_are_corrected_or_undone() {
        let (state, _dir) = world("Sword", "translated", None).await;
        sqlx::query(
            "UPDATE segments SET target_text = '', status = 'untranslated' WHERE id = 's2'",
        )
        .execute(&state.db)
        .await
        .unwrap();
        let run = ProjectLock::acquire(&state.data_dir, "p").await.unwrap();
        let refused = correct_segment_core(&state, "p", "s2", "Blade", String::new()).await;
        assert!(matches!(refused, Err(EditRefusal::Pending(_))));
        let corrected = correct(&state, "s1", "Sword", "Saber").await;
        undo_correction_core(&state, &corrected.correction)
            .await
            .unwrap();
        // Emptied, the line waits for the run.
        drop(run);
        let emptied = correct(&state, "s1", "Sword", "").await;
        let _run = ProjectLock::acquire(&state.data_dir, "p").await.unwrap();
        assert!(matches!(
            undo_correction_core(&state, &emptied.correction).await,
            Err(UndoRefusal::Pending)
        ));
    }

    #[test]
    fn line_breaks_follow_the_game() {
        assert_eq!(
            with_line_breaks_of("犬\r\n猫", "Chien\nChat"),
            "Chien\r\nChat"
        );
        assert_eq!(
            with_line_breaks_of("犬\r\n猫", "Chien\r\nChat"),
            "Chien\r\nChat"
        );
        assert_eq!(
            with_line_breaks_of("犬\n猫", "Chien\r\nChat"),
            "Chien\nChat"
        );
    }

    #[tokio::test]
    async fn the_place_of_a_line_is_the_one_of_the_list() {
        let (state, _dir) = world("", "untranslated", None).await;
        sqlx::query(
            "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
             VALUES ('a', 'p', 'Actors.json', '/none/Actors.json', 'data'); \
             INSERT INTO segments (id, source_file_id, json_key, source_text) \
             VALUES ('s0', 'a', '/0', 'リン')",
        )
        .execute(&state.db)
        .await
        .unwrap();
        let all = list_project_segments(&state.db, "p", &SegmentFilter::default(), 9, 0)
            .await
            .unwrap();
        assert_eq!(all.items.len(), 3);
        for (place, segment) in all.items.iter().enumerate() {
            let found = segment_place(&state.db, "p", &segment.id).await.unwrap();
            assert_eq!(found, Some(place as i64), "{}", segment.id);
        }
        assert_eq!(
            untranslated_ids(&state.db, "p").await.unwrap(),
            ["s0", "s1", "s2"]
        );
        assert_eq!(segment_place(&state.db, "other", "s1").await.unwrap(), None);

        // The same numbers, whatever is asked for.
        let ids = segment_ids(&state.db, "p", &SegmentFilter::default())
            .await
            .unwrap();
        for (place, id) in ids.iter().enumerate() {
            let asked = [id.clone(), "elsewhere".to_string()];
            let numbers = segment_numbers(&state.db, "p", &asked).await.unwrap();
            assert_eq!(numbers, HashMap::from([(id.clone(), place as i64 + 1)]));
        }
        let elsewhere = segment_numbers(&state.db, "other", &ids).await.unwrap();
        assert!(elsewhere.is_empty());
    }
}
