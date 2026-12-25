//! Tauri commands for QA checks and Translation Memory queries.

use crate::{
    core::{qa, report, segments::check_segment_live, tm},
    domain::types::QaReport,
    state::AppState,
};

/// Return TM fuzzy suggestions for a given source text.
/// Exact matches (score 1.0) sort to the top; fuzzy matches follow.
#[tauri::command]
pub async fn get_tm_suggestions(
    source_text: String,
    lang_pair: String,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<tm::TmSuggestion>, String> {
    tm::lookup_fuzzy(&source_text, &lang_pair, 0.80, 5, &state.db)
        .await
        .map_err(|e| e.to_string())
}

/// Run QA checks on a (source, target) pair and return the result.
///
/// When `project_id` and `segment_id` are provided, resolves only terminology
/// occurrences attached to that segment. The project engine is loaded from the
/// DB so live QA matches the batch pipeline. Engine precedence: explicit param
/// > `projects.engine` > `"mv_mz"`.
#[tauri::command]
pub async fn qa_check_segment(
    source_text: String,
    target_text: String,
    engine: Option<String>,
    project_id: Option<String>,
    segment_id: Option<String>,
    state: tauri::State<'_, AppState>,
) -> Result<qa::QaResult, String> {
    Ok(check_segment_live(
        &state.db,
        &source_text,
        &target_text,
        engine.as_deref(),
        project_id.as_deref(),
        segment_id.as_deref(),
    )
    .await)
}

/// Return a QA summary for all segments in a project.
#[tauri::command]
pub async fn get_qa_report(
    project_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<QaReport, String> {
    let (summary, _) = report::preview_project(&state.db, &project_id)
        .await
        .map_err(|error| error.to_string())?;
    Ok(summary)
}
