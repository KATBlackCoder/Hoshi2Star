//! The routes that read. Texts of the game and of the model are given as they
//! are, in JSON: the page shows them as text.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::answer::{Answer, ApiError, Json, Path, Query};
use super::position;
use super::server::Site;
use crate::cli::quality::is_critical;
use crate::cli::segments::{control, BlockedLine, Control};
use crate::cli::{projects, Context};
use crate::core::project_lock::ProjectLock;
use crate::core::projects::list_projects_core;
use crate::core::qa::QaError;
use crate::core::run_status::{self, RunState};
use crate::core::segments::{list_project_segments, segment_place, SegmentFilter};
use crate::domain::types::{Project, ProjectStats, SegmentSearchHit};
use crate::llm::context::build_context_bundles;

/// Most lines in one answer.
const PAGE: usize = 100;

/// The last check of each project, for its next pages. One at a time.
#[derive(Default)]
pub struct Checks(Mutex<HashMap<String, (u64, Arc<Control>)>>);

impl Checks {
    /// The check `known`, if it is still the last one, or a new one.
    async fn get(
        &self,
        site: &Site,
        project_id: &str,
        known: Option<u64>,
    ) -> Result<(u64, Arc<Control>), ApiError> {
        let mut checks = self.0.lock().await;
        let last = checks.get(project_id).map_or(0, |(number, _)| *number);
        if let Some((number, control)) = checks.get(project_id) {
            if known == Some(*number) {
                return Ok((*number, Arc::clone(control)));
            }
        }
        let control = control(&site.context, &site.state, project_id)
            .await
            .map_err(|error| site.refused(error))?;
        let check = (last + 1, Arc::new(control));
        checks.insert(project_id.to_string(), check.clone());
        Ok(check)
    }
}

impl Site {
    pub fn failed(&self, error: impl ToString) -> ApiError {
        self.refused(self.context.engine_error(error))
    }

    async fn projects(&self) -> Result<Vec<Project>, ApiError> {
        list_projects_core(&self.state)
            .await
            .map_err(|error| self.failed(error))
    }

    /// The project with this id: here, neither its start nor a name will do.
    pub async fn project(&self, id: &str) -> Result<Project, ApiError> {
        let mut projects = self.projects().await?;
        projects.retain(|project| project.id == id);
        projects.pop().ok_or_else(|| self.no_project())
    }

    fn no_project(&self) -> ApiError {
        let message = self.context.lang().tr(
            "Ce projet n'est plus dans la liste.",
            "This project is no longer in the list.",
        );
        ApiError::new(StatusCode::NOT_FOUND, "project_not_found", message)
    }

    async fn stats(&self, project_id: &str) -> Result<ProjectStats, ApiError> {
        projects::stats(&self.context, &self.state, project_id)
            .await
            .map_err(|error| self.refused(error))
    }
}

fn is_busy(site: &Site, project_id: &str) -> bool {
    ProjectLock::is_busy(&site.state.data_dir, project_id)
}

/// `GET /api/projects`
pub async fn projects(State(site): State<Arc<Site>>) -> Answer {
    let projects = site.projects().await?;
    let titles = projects::titles(&projects);
    let mut answers = Vec::new();
    for (project, title) in projects.iter().zip(titles) {
        let stats = site.stats(&project.id).await?;
        answers.push(json!({
            "id": project.id,
            "title": title,
            "missing": projects::is_missing(project),
            "stats": stats,
            "busy": is_busy(&site, &project.id),
        }));
    }
    Ok(Json(json!({ "projects": answers })))
}

/// `GET /api/projects/{project}/status`: asked every two seconds, so only
/// counts and what the lock says.
pub async fn status(State(site): State<Arc<Site>>, Path(id): Path<String>) -> Answer {
    let all = site.projects().await?;
    let titles = projects::titles(&all);
    let found = all.iter().zip(titles).find(|(project, _)| project.id == id);
    let (project, title) = found.ok_or_else(|| site.no_project())?;
    let stats = site.stats(&project.id).await?;
    let busy = is_busy(&site, &project.id);
    // A run that crashed still says "running": the lock tells the truth.
    let run = run_status::read(&site.state.data_dir, &project.id)
        .filter(|run| busy && run.state == RunState::Running)
        .map(|run| json!({ "done": run.done, "total": run.total }));
    let waiting = site
        .link
        .waiting()
        .map(|waiting| json!({ "projectId": waiting.project_id, "title": waiting.title }));
    let mut place = Value::Null;
    if let Some(segment) = position::read(&site.state.data_dir, &project.id) {
        let offset = segment_place(&site.state.db, &project.id, &segment)
            .await
            .map_err(|error| site.failed(error))?;
        if let Some(offset) = offset {
            place = json!({ "segmentId": segment, "offset": offset });
        }
    }
    Ok(Json(json!({
        "id": project.id,
        "title": title,
        "engine": project.engine,
        "sourceLang": project.source_lang,
        "targetLang": project.target_lang,
        "stats": stats,
        "busy": busy,
        "run": run,
        "waiting": waiting,
        "position": place,
    })))
}

pub fn line(segment: &SegmentSearchHit) -> Value {
    json!({
        "id": segment.id,
        "file": segment.file_name,
        "speaker": segment.speaker,
        "source": segment.source_text,
        "target": segment.target_text,
        "status": segment.status,
    })
}

/// What the control thinks of a line, in the words of the menu.
pub fn verdict(context: &Context, translated: bool, errors: &[QaError]) -> Value {
    let kind = if !translated || is_critical(errors) {
        "toCorrect"
    } else if errors.is_empty() {
        return json!({ "kind": "ok", "reasons": [] });
    } else {
        "pointedOut"
    };
    let line = BlockedLine {
        id: String::new(),
        source: String::new(),
        target: String::new(),
        errors: if translated {
            errors.to_vec()
        } else {
            Vec::new()
        },
    };
    json!({ "kind": kind, "reasons": line.reasons(context.lang()) })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lines {
    #[serde(default)]
    untranslated: bool,
    search: Option<String>,
    /// Only these lines, separated by commas.
    ids: Option<String>,
    #[serde(default)]
    offset: u32,
    limit: Option<usize>,
}

/// `GET /api/projects/{project}/segments`
pub async fn segments(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Query(asked): Query<Lines>,
) -> Answer {
    let project = site.project(&id).await?;
    let filter = SegmentFilter {
        status: asked.untranslated.then(|| "untranslated".to_string()),
        search: asked.search.filter(|text| !text.is_empty()),
        ids: asked
            .ids
            .map(|ids| ids.split(',').map(str::to_string).collect()),
    };
    let limit = asked.limit.unwrap_or(PAGE).min(PAGE);
    let found = list_project_segments(
        &site.state.db,
        &project.id,
        &filter,
        limit as i64,
        i64::from(asked.offset),
    )
    .await
    .map_err(|error| site.failed(error))?;
    Ok(Json(json!({
        "total": found.total,
        "offset": asked.offset,
        "lines": found.items.iter().map(line).collect::<Vec<_>>(),
    })))
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    #[default]
    ToCorrect,
    PointedOut,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Checked {
    #[serde(default)]
    filter: Kind,
    /// The verdict of these lines instead, separated by commas: the ones the
    /// page shows, whatever its filter.
    ids: Option<String>,
    /// Number of a check already made, to read its other lines.
    known: Option<u64>,
    #[serde(default)]
    offset: usize,
    limit: Option<usize>,
}

/// `GET /api/projects/{project}/check`: the control of the whole project, the
/// only one that tells whether the export is possible.
pub async fn check(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Query(asked): Query<Checked>,
) -> Answer {
    let project = site.project(&id).await?;
    let (number, control) = site.checks.get(&site, &project.id, asked.known).await?;
    let limit = asked.limit.unwrap_or(PAGE).min(PAGE);
    let empty = |id: &String| (id.clone(), verdict(&site.context, false, &[]));
    let wrong = |line: &BlockedLine| {
        let verdict = verdict(&site.context, true, &line.errors);
        (line.id.clone(), verdict)
    };
    let (total, page): (usize, Vec<(String, Value)>) = match (&asked.ids, asked.filter) {
        (Some(ids), _) => {
            let ids: Vec<&str> = ids.split(',').take(PAGE).collect();
            let shown = |id: &str| ids.contains(&id);
            let mut verdicts: HashMap<String, Value> = control
                .critical
                .iter()
                .chain(&control.pointed_out)
                .filter(|line| shown(&line.id))
                .map(wrong)
                .collect();
            verdicts.extend(
                control
                    .untranslated
                    .iter()
                    .filter(|id| shown(id))
                    .map(empty),
            );
            let known = |id: &&str| {
                let verdict = verdicts.remove(*id);
                let verdict = verdict.unwrap_or_else(|| self::verdict(&site.context, true, &[]));
                (id.to_string(), verdict)
            };
            (ids.len(), ids.iter().map(known).collect())
        }
        (None, Kind::ToCorrect) => {
            let critical = control.critical.iter().map(wrong);
            let all = critical.chain(control.untranslated.iter().map(empty));
            (
                control.total(),
                all.skip(asked.offset).take(limit).collect(),
            )
        }
        (None, Kind::PointedOut) => {
            let all = control.pointed_out.iter().map(wrong);
            (
                control.pointed_out.len(),
                all.skip(asked.offset).take(limit).collect(),
            )
        }
    };
    // The texts as they are now: a line may have changed since the check.
    let filter = SegmentFilter {
        ids: Some(page.iter().map(|(id, _)| id.clone()).collect()),
        ..SegmentFilter::default()
    };
    let found = list_project_segments(&site.state.db, &project.id, &filter, PAGE as i64, 0)
        .await
        .map_err(|error| site.failed(error))?;
    let lines: Vec<Value> = page
        .into_iter()
        .filter_map(|(id, verdict)| {
            let segment = found.items.iter().find(|segment| segment.id == id)?;
            let mut line = line(segment);
            line["verdict"] = verdict;
            Some(line)
        })
        .collect();
    Ok(Json(json!({
        "number": number,
        "toCorrect": control.total(),
        "pointedOut": control.pointed_out.len(),
        "total": total,
        "offset": asked.offset,
        "lines": lines,
    })))
}

/// `GET /api/projects/{project}/segments/{segment}/context`: the lines around,
/// as the model saw them. Empty when the engine does not give their order.
pub async fn context(
    State(site): State<Arc<Site>>,
    Path((id, segment)): Path<(String, String)>,
) -> Answer {
    let project = site.project(&id).await?;
    let known = segment_place(&site.state.db, &project.id, &segment)
        .await
        .map_err(|error| site.failed(error))?;
    if known.is_none() {
        return Err(unknown_segment(&site));
    }
    let bundles = build_context_bundles(&site.state.db, &project.engine, &[segment])
        .await
        .map_err(|error| site.failed(error))?;
    let bundle = bundles.into_iter().next().unwrap_or_default();
    let Some(prompt) = bundle.prompt else {
        return Ok(Json(json!({ "previous": [], "following": [] })));
    };
    // The translations are given apart, in the order of the game.
    let targets = &bundle.qa_neighbors.known_targets;
    let before = prompt.previous.len();
    let lines = |lines: &[crate::llm::context::NeighborLine], first: usize| -> Vec<Value> {
        let lines = lines.iter().enumerate();
        lines
            .map(|(index, line)| {
                json!({
                    "speaker": line.speaker,
                    "source": line.text,
                    "target": targets.get(first + index),
                })
            })
            .collect()
    };
    Ok(Json(json!({
        "previous": lines(&prompt.previous, 0),
        "following": lines(&prompt.following, before),
    })))
}

pub fn unknown_segment(site: &Site) -> ApiError {
    let message = site.context.lang().tr(
        "Cette ligne n'est pas dans ce projet.",
        "This line is not in this project.",
    );
    ApiError::new(StatusCode::NOT_FOUND, "unknown_segment", message)
}
