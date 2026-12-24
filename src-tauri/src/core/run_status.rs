//! What a translation run is doing, for the other programs (plan CL, CL-D11).
//!
//! The running program writes `<data_dir>/runs/<project_id>.json`, at most once
//! per second. Another one asks it to stop through a file beside it that names
//! the run: a request left by an earlier run never stops the next one.
//!
//! A run is really active only while its project is locked: after a crash the
//! file still says `running`, but the system has released the lock.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::core::project_lock::file_stem;
use crate::utils::{atomic, time::now_iso8601};

const WRITE_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Running,
    /// Automatic rest between two batches.
    Cooling,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunStatus {
    pub run_id: String,
    pub project_id: String,
    pub state: RunState,
    pub done: usize,
    pub total: usize,
    /// Game file being translated.
    pub file: Option<String>,
    pub provider: String,
    pub model: String,
    pub started_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StopRequest {
    run_id: String,
}

fn status_path(data_dir: &Path, project_id: &str) -> PathBuf {
    data_dir
        .join("runs")
        .join(format!("{}.json", file_stem(project_id)))
}

fn stop_path(data_dir: &Path, project_id: &str) -> PathBuf {
    data_dir
        .join("runs")
        .join(format!("{}.stop.json", file_stem(project_id)))
}

/// The last run of the project, finished or not. `None` when there is none, or
/// when the file cannot be read: it is only information.
pub fn read(data_dir: &Path, project_id: &str) -> Option<RunStatus> {
    let bytes = std::fs::read(status_path(data_dir, project_id)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Ask the run `run_id` to stop after its current batch.
pub fn request_stop(data_dir: &Path, project_id: &str, run_id: &str) -> std::io::Result<()> {
    let request = serde_json::to_vec(&StopRequest {
        run_id: run_id.to_string(),
    })?;
    atomic::write(&stop_path(data_dir, project_id), &request)
}

/// The running program's side.
pub struct RunStatusWriter {
    data_dir: PathBuf,
    current: Mutex<Current>,
}

struct Current {
    status: RunStatus,
    written: Option<Instant>,
}

impl RunStatusWriter {
    /// Prepare a run. Nothing is written before [`Self::start`]: a run refused
    /// because the project is busy must not hide the one it met.
    pub fn new(data_dir: &Path, project_id: &str, provider: &str, model: &str) -> Self {
        let now = now_iso8601();
        Self {
            data_dir: data_dir.to_path_buf(),
            current: Mutex::new(Current {
                status: RunStatus {
                    run_id: uuid::Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    state: RunState::Running,
                    done: 0,
                    total: 0,
                    file: None,
                    provider: provider.to_string(),
                    model: model.to_string(),
                    started_at: now.clone(),
                    updated_at: now,
                },
                written: None,
            }),
        }
    }

    pub fn run_id(&self) -> String {
        self.lock().status.run_id.clone()
    }

    pub fn start(&self, total: usize) {
        self.change(true, |status| status.total = total);
    }

    /// Record a step; written if the last write is old enough.
    pub fn update(&self, change: impl FnOnce(&mut RunStatus)) {
        self.change(false, change);
    }

    /// Record the end. Does nothing if the run never started.
    pub fn finish(&self, state: RunState) {
        if self.lock().written.is_some() {
            self.change(true, |status| status.state = state);
        }
    }

    /// Whether another program asked for this very run to stop.
    pub fn stop_requested(&self) -> bool {
        let (project_id, run_id) = {
            let current = self.lock();
            (
                current.status.project_id.clone(),
                current.status.run_id.clone(),
            )
        };
        std::fs::read(stop_path(&self.data_dir, &project_id))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<StopRequest>(&bytes).ok())
            .is_some_and(|request| request.run_id == run_id)
    }

    fn change(&self, now: bool, change: impl FnOnce(&mut RunStatus)) {
        let mut current = self.lock();
        change(&mut current.status);
        let recent = current
            .written
            .is_some_and(|written| written.elapsed() < WRITE_INTERVAL);
        if recent && !now {
            return;
        }
        current.written = Some(Instant::now());
        current.status.updated_at = now_iso8601();
        // A run never stops because its state could not be written.
        let path = status_path(&self.data_dir, &current.status.project_id);
        let written = serde_json::to_vec(&current.status)
            .map_err(std::io::Error::from)
            .and_then(|bytes| atomic::write(&path, &bytes));
        if let Err(error) = written {
            log::warn!("run status not written: {error}");
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Current> {
        self.current
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";

    #[test]
    fn a_run_that_never_started_leaves_the_previous_state() {
        let dir = tempfile::tempdir().unwrap();
        let first = RunStatusWriter::new(dir.path(), ID, "ollama", "m");
        first.start(3);
        let refused = RunStatusWriter::new(dir.path(), ID, "ollama", "m");
        refused.finish(RunState::Failed);
        assert_eq!(read(dir.path(), ID).unwrap().run_id, first.run_id());
    }

    #[test]
    fn steps_are_written_at_most_once_per_second_and_the_end_always() {
        let dir = tempfile::tempdir().unwrap();
        let run = RunStatusWriter::new(dir.path(), ID, "ollama", "m");
        run.start(9);
        run.update(|status| status.done = 4);
        assert_eq!(read(dir.path(), ID).unwrap().done, 0, "too soon");
        run.finish(RunState::Completed);
        let last = read(dir.path(), ID).unwrap();
        assert_eq!((last.done, last.total), (4, 9));
        assert_eq!(last.state, RunState::Completed);
    }

    #[test]
    fn only_a_request_naming_this_run_stops_it() {
        let dir = tempfile::tempdir().unwrap();
        let run = RunStatusWriter::new(dir.path(), ID, "ollama", "m");
        assert!(!run.stop_requested());
        request_stop(dir.path(), ID, "another-run").unwrap();
        assert!(!run.stop_requested());
        request_stop(dir.path(), ID, &run.run_id()).unwrap();
        assert!(run.stop_requested());
    }
}
