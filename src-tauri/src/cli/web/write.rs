//! The routes that write: a line, its undoing, and the last line read.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Extension;
use serde::Deserialize;
use serde_json::{json, Value};

use super::access::Session;
use super::answer::{Answer, ApiError, Json, Path};
use super::lines_per_page::{self, LinesPerPage};
use super::position;
use super::read::{unknown_segment, verdict};
use super::server::Site;
use crate::cli::segments::edit_error;
use crate::core::qa::QaResult;
use crate::core::segments::{
    check_segment_live, correct_segment_core, segment_place, undo_correction_core, EditRefusal,
    SegmentFilter, UndoRefusal,
};
use crate::domain::types::Segment;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correcting {
    target: String,
    /// The text the page showed (WB-D6): always asked for here.
    expected: String,
}

/// `PUT /api/projects/{project}/segments/{segment}`
pub async fn correct(
    State(site): State<Arc<Site>>,
    Extension(session): Extension<Session>,
    Path((id, segment)): Path<(String, String)>,
    Json(asked): Json<Correcting>,
) -> Answer {
    let project = site.project(&id).await?;
    let _writing = site
        .exports
        .writing(&project.id, site.context.lang())
        .await?;
    let written = correct_segment_core(
        &site.state,
        &project.id,
        &segment,
        &asked.target,
        asked.expected,
    )
    .await;
    // Even after a failure: something may have been written.
    site.link.forget_blocked();
    let written = match written {
        Ok(written) => written,
        Err(EditRefusal::Unknown(_)) => return Err(unknown_segment(&site)),
        Err(EditRefusal::Failed(message)) => return Err(site.failed(message)),
        Err(refusal) => return Err(site.refused(edit_error(&site.context, refusal))),
    };
    site.corrections().insert(session, written.correction);
    answer(&site, &project.id, &written.segment, &written.qa).await
}

/// `POST /api/projects/{project}/segments/{segment}/undo`: the last correction
/// of this tab, if it is this one.
pub async fn undo(
    State(site): State<Arc<Site>>,
    Extension(session): Extension<Session>,
    Path((id, segment)): Path<(String, String)>,
) -> Answer {
    let project = site.project(&id).await?;
    let lang = site.context.lang();
    let _writing = site.exports.writing(&project.id, lang).await?;
    let refused = |code, message| Err(ApiError::new(StatusCode::CONFLICT, code, message));
    let correction = site.corrections().get(&session).cloned();
    let correction = correction.filter(|correction| {
        correction.segment_id == segment && correction.project_id == project.id
    });
    let Some(correction) = correction else {
        return refused(
            "nothing_to_undo",
            lang.tr(
                "Seule ta dernière correction peut être annulée.",
                "Only your last correction can be undone.",
            ),
        );
    };
    let undone = undo_correction_core(&site.state, &correction).await;
    site.link.forget_blocked();
    if !matches!(
        undone,
        Err(UndoRefusal::Pending | UndoRefusal::Exporting | UndoRefusal::Failed(_))
    ) {
        // Done, or never possible again.
        site.corrections().remove(&session);
    }
    match undone {
        Ok(segment) => {
            let qa = check_segment_live(
                &site.state.db,
                &segment.source_text,
                &segment.target_text,
                None,
                Some(&project.id),
                Some(&segment.id),
            )
            .await;
            answer(&site, &project.id, &segment, &qa).await
        }
        Err(UndoRefusal::LineChanged) => refused(
            "segment_changed",
            lang.tr(
                "Cette ligne a changé depuis ta correction : elle reste comme elle est.",
                "This line has changed since your correction: it stays as it is.",
            ),
        ),
        Err(UndoRefusal::MemoryChanged) => refused(
            "memory_changed",
            lang.tr(
                "Le même texte a été corrigé ailleurs depuis : rien n'a été annulé.",
                "The same text was corrected elsewhere since: nothing was undone.",
            ),
        ),
        Err(UndoRefusal::Pending) => Err(site.refused(edit_error(
            &site.context,
            EditRefusal::Pending(vec![segment]),
        ))),
        Err(UndoRefusal::Exporting) => {
            Err(site.refused(edit_error(&site.context, EditRefusal::Exporting)))
        }
        Err(UndoRefusal::Failed(message)) => Err(site.failed(message)),
    }
}

/// A line just written, and what the control of the line alone thinks of it:
/// the one of the project comes later (WB-D10).
async fn answer(site: &Site, project_id: &str, segment: &Segment, qa: &QaResult) -> Answer {
    let filter = SegmentFilter {
        ids: Some(vec![segment.id.clone()]),
        ..SegmentFilter::default()
    };
    let (_, mut lines) = site.lines(project_id, &filter, 1, 0).await?;
    let translated = segment.status != "untranslated";
    let mut line = lines.pop().unwrap_or(Value::Null);
    line["verdict"] = verdict(&site.context, translated, &qa.errors);
    Ok(Json(json!({ "line": line })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reading {
    segment_id: String,
}

/// `PUT /api/projects/{project}/position`
pub async fn position(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Json(asked): Json<Reading>,
) -> Answer {
    let project = site.project(&id).await?;
    let known = segment_place(&site.state.db, &project.id, &asked.segment_id)
        .await
        .map_err(|error| site.failed(error))?;
    if known.is_none() {
        return Err(unknown_segment(&site));
    }
    position::write(&site.state.data_dir, &project.id, &asked.segment_id)
        .map_err(|error| site.failed(error))?;
    Ok(Json(json!({})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Showing {
    lines_per_page: LinesPerPage,
}

/// `PUT /api/lines-per-page`: for all the projects.
pub async fn lines_per_page(State(site): State<Arc<Site>>, Json(asked): Json<Showing>) -> Answer {
    lines_per_page::write(&site.state.data_dir, asked.lines_per_page)
        .map_err(|error| site.failed(error))?;
    Ok(Json(json!({})))
}
