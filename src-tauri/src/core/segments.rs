//! The lines of a project: list them, check them, correct them. Shared by the
//! app and the terminal.

use serde::Deserialize;
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::{
    core::{
        manifest,
        project_lock::{LockError, ProjectLock},
        qa,
        terminology::resolver,
        text_fit, tm,
    },
    db::project_context::ProjectContext,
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
    /// Only these lines.
    pub ids: Option<Vec<String>>,
}

/// The lines of a project, file after file, in the order of the game.
pub async fn list_project_segments(
    pool: &SqlitePool,
    project_id: &str,
    filter: &SegmentFilter,
    limit: i64,
    offset: i64,
) -> Result<SegmentSearchResult, sqlx::Error> {
    let restrict = |query: &mut QueryBuilder<Sqlite>| -> Result<(), sqlx::Error> {
        query
            .push(
                " FROM segments s JOIN source_files sf ON s.source_file_id = sf.id \
                 WHERE sf.project_id = ",
            )
            .push_bind(project_id.to_string());
        if let Some(status) = &filter.status {
            query.push(" AND s.status = ").push_bind(status.clone());
        }
        if let Some(text) = &filter.search {
            let pattern = containing(text);
            query
                .push(" AND (s.source_text LIKE ")
                .push_bind(pattern.clone())
                .push(r" ESCAPE '\' OR s.target_text LIKE ")
                .push_bind(pattern)
                .push(r" ESCAPE '\')");
        }
        if let Some(ids) = &filter.ids {
            // One bind however many lines: SQLite limits their number.
            let ids =
                serde_json::to_string(ids).map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
            query
                .push(" AND s.id IN (SELECT value FROM json_each(")
                .push_bind(ids)
                .push("))");
        }
        Ok(())
    };

    let mut count = QueryBuilder::new("SELECT COUNT(*)");
    restrict(&mut count)?;
    let total = count.build_query_scalar().fetch_one(pool).await?;

    let mut items = QueryBuilder::new("SELECT s.*, sf.file_name");
    restrict(&mut items)?;
    items
        .push(" ORDER BY sf.file_name, s.rowid LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);
    let items = items.build_query_as().fetch_all(pool).await?;
    Ok(SegmentSearchResult { items, total })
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
    // Fetch source_text + project context for QA, TM and manifest refresh.
    let (
        source_text,
        segment_kind,
        context_json,
        json_key,
        engine,
        project_id,
        source_lang,
        target_lang,
    ): (
        String,
        String,
        Option<String>,
        String,
        String,
        String,
        String,
        String,
    ) = sqlx::query_as::<
        _,
        (
            String,
            String,
            Option<String>,
            String,
            String,
            String,
            String,
            String,
        ),
    >(
        "SELECT s.source_text, s.segment_kind, s.context_json, s.json_key, p.engine, p.id, \
                COALESCE(p.source_language, 'ja'), \
                COALESCE(p.target_language, 'en') \
             FROM segments s \
             JOIN source_files sf ON s.source_file_id = sf.id \
             JOIN projects p ON sf.project_id = p.id \
             WHERE s.id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    let is_empty = target_text.trim().is_empty();
    let (stored_target, status, qa_score) = if is_empty {
        ("", "untranslated", None)
    } else {
        // QA check — the project's engine plus the segment's own placeholder
        // syntax (System terms / plugin templates protect bare `%n`).
        let qa_result = qa::check_segment(
            &source_text,
            &target_text,
            &[],
            &engine,
            &segment_kind,
            context_json.as_deref(),
            Some(json_key.as_str()),
        );
        (
            target_text.as_str(),
            "translated",
            Some(qa_result.score as i64),
        )
    };

    // Held until the line is written: a run starting now waits for it.
    let edit = match ProjectLock::for_edit(&state.data_dir, &project_id) {
        Ok(lock) => Some(lock),
        Err(LockError::Busy) => {
            refuse_pending_segment(&state.db, &id).await?;
            None
        }
        Err(error) => return Err(error.to_string()),
    };

    // Update DB with new translation + QA score
    sqlx::query(
        "UPDATE segments \
         SET target_text = ?, status = ?, qa_score = ?, \
             updated_at = datetime('now') \
         WHERE id = ?",
    )
    .bind(stored_target)
    .bind(status)
    .bind(qa_score)
    .bind(&id)
    .execute(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    drop(edit);

    // Insert into TM (best-effort — never fail the command if TM insert fails).
    if !is_empty {
        let lang_pair = format!("{source_lang}-{target_lang}");
        let _ = tm::insert(&source_text, &target_text, &engine, &lang_pair, &state.db).await;
    }

    // Update manifest stats (best-effort — indicative only, never blocks the command)
    manifest::refresh_stats(&state.db, &project_id).await;

    sqlx::query_as::<_, Segment>(
        "SELECT id, source_file_id, json_key, source_text, target_text, \
                segment_kind, scene_id, sequence_index, speaker, branch_path, \
                context_json, text_category, status, qa_score, created_at, updated_at \
         FROM segments WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| e.to_string())
}

/// Stable marker of an edit refused because a run will translate the line.
pub const SEGMENT_PENDING_IN_RUN: &str = "segment_pending_in_run";

/// A new translation for one line; empty to remove it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentEdit {
    pub id: String,
    pub target: String,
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
    /// The database failed; the lines before this one may be written.
    Failed(String),
}

/// Write several translations of one project, like [`update_segment_core`]
/// for each. Everything is checked before the first one is written. Returns
/// each line with its QA result, in the order given.
pub async fn update_segments_core(
    state: &AppState,
    project_id: &str,
    edits: Vec<SegmentEdit>,
) -> Result<Vec<(Segment, qa::QaResult)>, EditRefusal> {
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

    // Held until the last line is written: no run starts in between.
    let busy = match ProjectLock::for_edit(&state.data_dir, project_id) {
        Ok(lock) => Ok(lock),
        Err(LockError::Busy) => Err(()),
        Err(error) => return Err(EditRefusal::Failed(error.to_string())),
    };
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
            Some(true) if busy.is_err() => pending.push(edit.id.clone()),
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
        let segment = update_segment_core(state, edit.id, edit.target)
            .await
            .map_err(EditRefusal::Failed)?;
        let qa = check_segment_live(
            &state.db,
            &segment.source_text,
            &segment.target_text,
            None,
            Some(project_id),
            Some(&segment.id),
        )
        .await;
        written.push((segment, qa));
    }
    Ok(written)
}

/// Refuse a segment that a run picks up, by the run's own rule.
async fn refuse_pending_segment(db: &sqlx::SqlitePool, id: &str) -> Result<(), String> {
    let pending: bool = sqlx::query_scalar(&format!(
        "SELECT {} FROM segments WHERE id = ?",
        RESUMABLE_SEGMENT
    ))
    .bind(id)
    .fetch_one(db)
    .await
    .map_err(|error| error.to_string())?;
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
}
