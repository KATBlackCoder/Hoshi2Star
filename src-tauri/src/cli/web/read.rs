//! The routes that read. Texts of the game and of the model are given as they
//! are, in JSON: the page shows them as text.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::answer::{Answer, ApiError, Json, Path, Query};
use super::lines_per_page::{self, MOST};
use super::position;
use super::server::Site;
use crate::cli::quality::is_critical;
use crate::cli::segments::{control, BlockedLine, Control};
use crate::cli::{projects, Context};
use crate::core::project_lock::ProjectLock;
use crate::core::projects::list_projects_core;
use crate::core::qa::QaError;
use crate::core::run_status::{self, RunState};
use crate::core::segments::{
    count_segments, files_with_lines, list_project_segments, segment_ids, segment_numbers,
    segment_place, SegmentFilter,
};
use crate::core::terminology::renamed::outdated_lines;
use crate::domain::types::{Project, ProjectStats, SegmentSearchHit};
use crate::llm::context::build_context_bundles;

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

    /// How many lines match, and these ones, each with its number in the game.
    pub async fn lines(
        &self,
        project_id: &str,
        filter: &SegmentFilter,
        limit: usize,
        offset: u32,
    ) -> Result<(i64, Vec<Value>), ApiError> {
        let (limit, offset) = (limit.min(MOST) as i64, i64::from(offset));
        let found = list_project_segments(&self.state.db, project_id, filter, limit, offset)
            .await
            .map_err(|error| self.failed(error))?;
        let ids: Vec<String> = found.items.iter().map(|line| line.id.clone()).collect();
        let numbers = segment_numbers(&self.state.db, project_id, &ids)
            .await
            .map_err(|error| self.failed(error))?;
        let lines = found.items.iter();
        let lines = lines.map(|segment| line(segment, numbers.get(&segment.id).copied()));
        Ok((found.total, lines.collect()))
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
    let waiting = site.link.waiting().map(|waiting| {
        json!({
            "projectId": waiting.project_id,
            "title": waiting.title,
            "screen": waiting.screen,
        })
    });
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
        "export": site.exports.status(&project.id),
        "waiting": waiting,
        "position": place,
        "linesPerPage": lines_per_page::read(&site.state.data_dir),
    })))
}

/// `GET /api/projects/{project}/files`: their names, never where they are.
pub async fn files(State(site): State<Arc<Site>>, Path(id): Path<String>) -> Answer {
    let project = site.project(&id).await?;
    let files = files_with_lines(&site.state.db, &project.id)
        .await
        .map_err(|error| site.failed(error))?;
    let files: Vec<Value> = files
        .iter()
        .map(|file| json!({ "id": file.id, "name": file.file_name, "lines": file.lines }))
        .collect();
    Ok(Json(json!({ "files": files })))
}

fn line(segment: &SegmentSearchHit, number: Option<i64>) -> Value {
    json!({
        "id": segment.id,
        "number": number,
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

/// Where a page is, from a line rather than from a count: a list gets shorter
/// as its lines are corrected, and a line keeps its place in the game even
/// once it has left the list.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Place {
    /// Starts with this line, or the next one of the list.
    From,
    /// Starts after this line.
    After,
    /// Ends before this line.
    Before,
    /// The page of this line, among pages of `limit` lines.
    Around,
}

impl Place {
    /// The lines of the list to count before this place.
    fn until(self, line: String) -> (String, bool) {
        (line, matches!(self, Self::After))
    }

    /// The offset of the page, once they are counted.
    fn offset(self, counted: usize, limit: usize) -> usize {
        match self {
            Self::From | Self::After => counted,
            Self::Before => counted.saturating_sub(limit),
            Self::Around => counted - counted % limit.max(1),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lines {
    #[serde(default)]
    untranslated: bool,
    search: Option<String>,
    /// Identifier of a file.
    file: Option<String>,
    /// Only these lines, separated by commas.
    ids: Option<String>,
    /// Only the lines translated without the name of this entry.
    term: Option<String>,
    #[serde(default)]
    offset: u32,
    /// Instead of `offset`, with the identifier of `line`.
    place: Option<Place>,
    line: Option<String>,
    limit: Option<usize>,
}

/// `GET /api/projects/{project}/segments`
pub async fn segments(
    State(site): State<Arc<Site>>,
    Path(id): Path<String>,
    Query(asked): Query<Lines>,
) -> Answer {
    let project = site.project(&id).await?;
    let mut filter = SegmentFilter {
        status: asked.untranslated.then(|| "untranslated".to_string()),
        search: asked.search.filter(|text| !text.is_empty()),
        file: asked.file,
        ids: asked
            .ids
            .map(|ids| ids.split(',').map(str::to_string).collect()),
        until: None,
    };
    if let Some(term) = &asked.term {
        let outdated = outdated_lines(&site.state.db, &project.id, term)
            .await
            .map_err(|error| site.failed(error))?;
        filter.ids = Some(outdated.lines.into_iter().map(|line| line.id).collect());
    }
    let limit = asked.limit.unwrap_or(MOST).min(MOST);
    let mut offset = asked.offset;
    if let (Some(place), Some(line)) = (asked.place, asked.line) {
        filter.until = Some(place.until(line));
        let counted = count_segments(&site.state.db, &project.id, &filter)
            .await
            .map_err(|error| site.failed(error))?;
        filter.until = None;
        let counted = usize::try_from(counted).unwrap_or_default();
        offset = u32::try_from(place.offset(counted, limit)).unwrap_or(u32::MAX);
    }
    let (total, lines) = site.lines(&project.id, &filter, limit, offset).await?;
    Ok(Json(
        json!({ "total": total, "offset": offset, "lines": lines }),
    ))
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
    search: Option<String>,
    /// Identifier of a file.
    file: Option<String>,
    /// The verdict of these lines instead, separated by commas: the ones the
    /// page shows, whatever its filter.
    ids: Option<String>,
    /// Number of a check already made, to read its other lines.
    known: Option<u64>,
    #[serde(default)]
    offset: usize,
    /// Instead of `offset`, with the identifier of `line`.
    place: Option<Place>,
    line: Option<String>,
    /// Whether `line` was listed as `untranslated`: these ones come last.
    #[serde(default)]
    line_untranslated: bool,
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
    // Without its errors, a line has no translation.
    let wrong = |line: &BlockedLine| (line.id.clone(), Some(line.errors.clone()));
    let critical = control.critical.iter().map(wrong);
    let untranslated = control.untranslated.iter().map(|id| (id.clone(), None));
    let pointed_out = control.pointed_out.iter().map(wrong);
    let mut listed: Vec<(String, Option<Vec<QaError>>)> = match (&asked.ids, asked.filter) {
        (Some(ids), _) => {
            let all = critical.chain(untranslated).chain(pointed_out);
            let shown: HashSet<&str> = ids.split(',').take(MOST).collect();
            let mut known: HashMap<_, _> =
                all.filter(|(id, _)| shown.contains(id.as_str())).collect();
            let ids = ids.split(',').take(MOST);
            ids.map(|id| {
                let errors = known.remove(id).unwrap_or_else(|| Some(Vec::new()));
                (id.to_string(), errors)
            })
            .collect()
        }
        (None, Kind::ToCorrect) => critical.chain(untranslated).collect(),
        (None, Kind::PointedOut) => pointed_out.collect(),
    };
    let search = asked.search.filter(|text| !text.is_empty());
    if asked.ids.is_none() && (search.is_some() || asked.file.is_some()) {
        let filter = SegmentFilter {
            search,
            file: asked.file,
            ids: Some(listed.iter().map(|(id, _)| id.clone()).collect()),
            ..SegmentFilter::default()
        };
        let found = segment_ids(&site.state.db, &project.id, &filter)
            .await
            .map_err(|error| site.failed(error))?;
        let found: HashSet<String> = found.into_iter().collect();
        listed.retain(|(id, _)| found.contains(id));
    }
    let total = listed.len();
    let limit = asked.limit.unwrap_or(MOST).min(MOST);
    let mut offset = asked.offset;
    if let (Some(place), Some(line)) = (asked.place, asked.line) {
        let filter = SegmentFilter {
            ids: Some(listed.iter().map(|(id, _)| id.clone()).collect()),
            until: Some(place.until(line)),
            ..SegmentFilter::default()
        };
        let before = segment_ids(&site.state.db, &project.id, &filter)
            .await
            .map_err(|error| site.failed(error))?;
        let before: HashSet<String> = before.into_iter().collect();
        let counted = listed.iter().filter(|(id, errors)| {
            match (errors.is_none(), asked.line_untranslated) {
                (false, true) => true,
                (true, false) => false,
                _ => before.contains(id),
            }
        });
        offset = place.offset(counted.count(), limit);
    }
    let page: Vec<_> = listed.into_iter().skip(offset).take(limit).collect();
    // The texts as they are now: a line may have changed since the check.
    let filter = SegmentFilter {
        ids: Some(page.iter().map(|(id, _)| id.clone()).collect()),
        ..SegmentFilter::default()
    };
    let (_, texts) = site.lines(&project.id, &filter, MOST, 0).await?;
    let lines: Vec<Value> = page
        .into_iter()
        .filter_map(|(id, errors)| {
            let mut line = texts.iter().find(|line| line["id"] == id)?.clone();
            let translated = errors.is_some();
            line["untranslated"] = json!(!translated);
            line["verdict"] = verdict(&site.context, translated, &errors.unwrap_or_default());
            Some(line)
        })
        .collect();
    Ok(Json(json!({
        "number": number,
        "toCorrect": control.total(),
        "pointedOut": control.pointed_out.len(),
        "total": total,
        "offset": offset,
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
