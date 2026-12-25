//! The projects: list them, count their lines, delete one. Shared by the app
//! and the terminal.

use std::path::Path;

use crate::{
    core::{manifest, originals, project_lock::ProjectLock, segments::RESUMABLE_SEGMENT},
    domain::types::{Project, ProjectStats},
    state::AppState,
};

/// Project-wide counters. All four statuses are counted so that
/// `untranslated + translated + needs_review + reviewed == total_segments`.
pub(crate) async fn fetch_project_stats(
    pool: &sqlx::SqlitePool,
    project_id: &str,
) -> Result<ProjectStats, sqlx::Error> {
    let (
        file_count,
        total_segments,
        untranslated_count,
        translated_count,
        needs_review_count,
        reviewed_count,
        resumable_count,
    ) = sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64, i64)>(&format!(
        "SELECT \
                (SELECT COUNT(*) FROM source_files WHERE project_id = ?1), \
                (SELECT COUNT(*) FROM segments s \
                   JOIN source_files sf ON s.source_file_id = sf.id \
                   WHERE sf.project_id = ?1), \
                (SELECT COUNT(*) FROM segments s \
                   JOIN source_files sf ON s.source_file_id = sf.id \
                   WHERE sf.project_id = ?1 AND s.status = 'untranslated'), \
                (SELECT COUNT(*) FROM segments s \
                   JOIN source_files sf ON s.source_file_id = sf.id \
                   WHERE sf.project_id = ?1 AND s.status = 'translated'), \
                (SELECT COUNT(*) FROM segments s \
                   JOIN source_files sf ON s.source_file_id = sf.id \
                   WHERE sf.project_id = ?1 AND s.status = 'needs_review'), \
                (SELECT COUNT(*) FROM segments s \
                   JOIN source_files sf ON s.source_file_id = sf.id \
                   WHERE sf.project_id = ?1 AND s.status = 'reviewed'), \
                (SELECT COUNT(*) FROM segments \
                   WHERE source_file_id IN \
                     (SELECT id FROM source_files WHERE project_id = ?1) \
                   AND {})",
        RESUMABLE_SEGMENT
    ))
    .bind(project_id)
    .fetch_one(pool)
    .await?;

    Ok(ProjectStats {
        file_count,
        total_segments,
        untranslated_count,
        translated_count,
        needs_review_count,
        reviewed_count,
        resumable_count,
    })
}

/// `commands::project::list_projects` without Tauri.
pub(crate) async fn list_projects_core(state: &AppState) -> Result<Vec<Project>, String> {
    sqlx::query_as::<_, Project>(
        "SELECT id, name, engine, game_path, \
                COALESCE(source_language, 'ja') AS source_lang, \
                COALESCE(target_language, 'en') AS target_lang, \
                created_at, updated_at \
         FROM projects ORDER BY updated_at DESC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| e.to_string())
}

/// `commands::project::delete_project` without Tauri. Refused while an operation runs on the
/// project. The translation memory and the glossary terms, shared by every
/// project, are kept; the game folder too, except the manifest.
pub(crate) async fn delete_project_core(state: &AppState, project_id: &str) -> Result<(), String> {
    let _lock = ProjectLock::acquire(&state.data_dir, project_id)
        .await
        .map_err(|error| error.to_string())?;
    // Fetch game_path before deleting so we can remove the manifest
    let game_path: Option<String> =
        sqlx::query_scalar("SELECT game_path FROM projects WHERE id = ?")
            .bind(project_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| e.to_string())?;

    sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(project_id)
        .execute(&state.db)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(path) = game_path {
        // The folder may since hold the project of another opening.
        let other = manifest::read_manifest(&path).ok().flatten();
        if other.is_none_or(|manifest| manifest.project_id == project_id) {
            let _ = std::fs::remove_file(Path::new(&path).join(".hoshi2star.json"));
        }
    }
    originals::remove_snapshot(&state.data_dir, project_id);

    Ok(())
}
