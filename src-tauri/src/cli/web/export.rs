//! Export the game from the page (WB-D17): the export of the menu, with its
//! refusals and its warnings. The page only names the project.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError};

use axum::extract::State;
use axum::http::StatusCode;
use serde_json::{json, Value};
use tokio::sync::{RwLock, RwLockReadGuard};

use super::answer::{Answer, ApiError, Json, Path};
use super::server::Site;
use crate::cli::output::Lang;
use crate::cli::{opening, quality};

/// The exports asked for by the page. Each one goes to its end, whatever
/// becomes of the tab.
#[derive(Default)]
pub struct Exports {
    /// By project: none while it runs, then what was answered.
    last: std::sync::Mutex<HashMap<String, Option<Value>>>,
    /// An export starts when no line is being written, and none is written
    /// before its end: it would escape the check that allowed the export.
    writing: RwLock<()>,
}

impl Exports {
    fn held(&self) -> std::sync::MutexGuard<'_, HashMap<String, Option<Value>>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_running(&self, project_id: &str) -> bool {
        matches!(self.held().get(project_id), Some(None))
    }

    pub fn any_running(&self) -> bool {
        self.held().values().any(Option::is_none)
    }

    /// For a tab that was closed or loaded again since the start.
    pub fn status(&self, project_id: &str) -> Value {
        match self.held().get(project_id) {
            None => Value::Null,
            Some(answer) => json!({ "running": answer.is_none(), "answer": answer }),
        }
    }

    /// No export of the project starts while the returned value lives.
    pub async fn writing(
        &self,
        project_id: &str,
        lang: Lang,
    ) -> Result<RwLockReadGuard<'_, ()>, ApiError> {
        let writing = self.writing.read().await;
        if self.is_running(project_id) {
            return Err(under_way(lang.tr(
                "Un export de ce jeu est en cours. Rien n'a été écrit : enregistre après sa fin.",
                "An export of this game is running. Nothing was written: save after its end.",
            )));
        }
        Ok(writing)
    }
}

fn under_way(message: String) -> ApiError {
    ApiError::new(StatusCode::CONFLICT, "export_running", message)
}

/// The only export of a project, until this value is dropped.
struct Running {
    site: Arc<Site>,
    project_id: String,
}

impl Running {
    async fn start(site: &Arc<Site>, project_id: &str) -> Result<Self, ApiError> {
        let _alone = site.exports.writing.write().await;
        if site.exports.is_running(project_id) {
            return Err(under_way(site.context.lang().tr(
                "Un export de ce jeu est déjà en cours.",
                "An export of this game is already running.",
            )));
        }
        let project_id = project_id.to_string();
        site.exports.held().insert(project_id.clone(), None);
        Ok(Self {
            site: Arc::clone(site),
            project_id,
        })
    }

    fn end(self, answer: Value) {
        let exports = &self.site.exports;
        exports.held().insert(self.project_id.clone(), Some(answer));
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // It failed without an answer: another one may start.
        let mut last = self.site.exports.held();
        if matches!(last.get(&self.project_id), Some(None)) {
            last.remove(&self.project_id);
        }
    }
}

/// `POST /api/projects/{project}/export`
pub async fn export(State(site): State<Arc<Site>>, Path(id): Path<String>) -> Answer {
    let project = site.project(&id).await?;
    let running = Running::start(&site, &project.id).await?;
    // A task of its own: this request ends with its tab.
    let ours = Arc::clone(&site);
    let task = tokio::spawn(async move {
        let done = quality::export_project(&ours.context, &ours.state, &project).await;
        let answer = match done {
            Ok(outcome) => {
                let warnings = outcome.warnings.iter();
                let warnings: Vec<&str> = warnings.map(|told| told.message.as_str()).collect();
                Ok(json!({
                    "zipPath": outcome.data["zipPath"],
                    "unchanged": outcome.data["unchanged"],
                    "warnings": warnings,
                }))
            }
            Err(error) => Err(ours.refused(error)),
        };
        running.end(match &answer {
            Ok(done) => done.clone(),
            Err(error) => error.body(),
        });
        answer
    });
    task.await.map_err(|error| site.failed(error))?.map(Json)
}

/// `POST /api/projects/{project}/export/folder`: open it on this computer.
pub async fn folder(State(site): State<Arc<Site>>, Path(id): Path<String>) -> Answer {
    let folder = site.project(&id).await?.game_path;
    let opening = folder.clone();
    let opened = tokio::task::spawn_blocking(move || {
        let folder = std::path::Path::new(&opening);
        folder.is_dir() && opening::folder(folder)
    })
    .await
    .map_err(|error| site.failed(error))?;
    Ok(Json(json!({ "opened": opened, "folder": folder })))
}
