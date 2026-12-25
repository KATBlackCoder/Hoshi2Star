//! Locks shared by every Hoshi2Star process of an installation (plan CL,
//! CL-D8 and CL-D9): the app and the command-line tool may be open together.
//!
//! A lock is a file under `<data_dir>/locks/`, held through the operating
//! system: it is released when the holder drops it, and also when its process
//! crashes. The files stay behind, empty: removing one while another process
//! opens it would let two holders in.
//!
//! Two ways to hold a project:
//! - [`ProjectLock::acquire`], exclusive: a run, a scan, or an operation that
//!   replaces segments;
//! - [`ProjectLock::for_edit`], shared: the time to save one line. Edits do not
//!   exclude each other, and a starting run waits for them.
//!
//! An export has a lock of its own, [`ProjectLock::for_export`]: a run lets the
//! translated lines be corrected, an export does not, and the one of the app
//! does not ask for the project (CL-D8).
//!
//! The same process is refused like any other: a function that takes the lock
//! must not call another one that takes it too.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::core::originals;

/// How long an exclusive lock is retried before the project is reported busy:
/// the time for a line being saved, or a "is it busy?" probe, to end.
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(1);
const RETRY_INTERVAL: Duration = Duration::from_millis(25);

#[derive(Debug, Error)]
pub enum LockError {
    /// Starts with a stable marker the interface translates.
    #[error("project_busy: another operation is running on this project")]
    Busy,
    #[error("cannot use the lock file {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// A project held until this value is dropped.
#[derive(Debug)]
#[must_use = "the project is released as soon as the lock is dropped"]
pub struct ProjectLock {
    _file: File,
}

impl ProjectLock {
    /// Hold `project_id` alone, waiting up to one second for it.
    pub async fn acquire(data_dir: &Path, project_id: &str) -> Result<Self, LockError> {
        Self::alone(data_dir, &file_stem(project_id)).await
    }

    /// Hold `project_id` with other edits, or report it busy at once.
    pub fn for_edit(data_dir: &Path, project_id: &str) -> Result<Self, LockError> {
        Self::shared(data_dir, &file_stem(project_id))
    }

    /// Keep the lines of `project_id` as they are from the check of an export
    /// to its zip, waiting up to one second for one being saved. Two exports
    /// of a project exclude each other.
    pub async fn for_export(data_dir: &Path, project_id: &str) -> Result<Self, LockError> {
        Self::alone(data_dir, &export_stem(project_id)).await
    }

    /// Let no export of `project_id` start while a line is written, or report
    /// it busy if there is one.
    pub fn against_export(data_dir: &Path, project_id: &str) -> Result<Self, LockError> {
        Self::shared(data_dir, &export_stem(project_id))
    }

    async fn alone(data_dir: &Path, stem: &str) -> Result<Self, LockError> {
        let (file, path) = open(data_dir, stem)?;
        let deadline = Instant::now() + ACQUIRE_TIMEOUT;
        loop {
            match outcome(file.try_lock(), &path) {
                Ok(()) => return Ok(Self { _file: file }),
                Err(LockError::Busy) if Instant::now() < deadline => {
                    tokio::time::sleep(RETRY_INTERVAL).await;
                }
                Err(error) => return Err(error),
            }
        }
    }

    fn shared(data_dir: &Path, stem: &str) -> Result<Self, LockError> {
        let (file, path) = open(data_dir, stem)?;
        outcome(file.try_lock_shared(), &path)?;
        Ok(Self { _file: file })
    }

    /// Whether an operation holds `project_id` right now.
    pub fn is_busy(data_dir: &Path, project_id: &str) -> bool {
        matches!(Self::for_edit(data_dir, project_id), Err(LockError::Busy))
    }
}

/// The Wolf RPG decryption, one at a time per installation: it works on a game
/// folder that has no project yet, and every run shares `UberWolfConfig.json`.
#[derive(Debug)]
#[must_use = "another decryption may start as soon as the lock is dropped"]
pub struct WolfUnpackLock {
    _file: File,
}

impl WolfUnpackLock {
    pub fn try_acquire(data_dir: &Path) -> Result<Self, LockError> {
        let (file, path) = open(data_dir, "wolf-unpack")?;
        outcome(file.try_lock(), &path)?;
        Ok(Self { _file: file })
    }
}

/// Lock file name of a project. An id that is not one of ours (it may come
/// from a file in the game folder) is hashed: it can never leave `locks/`.
pub(crate) fn file_stem(project_id: &str) -> String {
    if originals::is_project_id(project_id) {
        project_id.to_string()
    } else {
        format!("{:x}", Sha256::digest(project_id.as_bytes()))
    }
}

fn export_stem(project_id: &str) -> String {
    format!("{}.export", file_stem(project_id))
}

fn open(data_dir: &Path, stem: &str) -> Result<(File, PathBuf), LockError> {
    let folder = data_dir.join("locks");
    let path = folder.join(format!("{stem}.lock"));
    let opened = std::fs::create_dir_all(&folder).and_then(|()| {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
    });
    match opened {
        Ok(file) => Ok((file, path)),
        Err(source) => Err(LockError::Io { path, source }),
    }
}

fn outcome(result: Result<(), TryLockError>, path: &Path) -> Result<(), LockError> {
    result.map_err(|error| match error {
        TryLockError::WouldBlock => LockError::Busy,
        TryLockError::Error(source) => LockError::Io {
            path: path.to_path_buf(),
            source,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
    const B: &str = "6fa459ea-ee8a-4ca4-894e-db77e160355e";

    #[tokio::test]
    async fn second_lock_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let _held = ProjectLock::acquire(dir.path(), A).await.unwrap();

        let error = ProjectLock::acquire(dir.path(), A).await.unwrap_err();
        assert!(matches!(error, LockError::Busy));
        assert!(error.to_string().starts_with("project_busy"));
        assert!(matches!(
            ProjectLock::for_edit(dir.path(), A),
            Err(LockError::Busy)
        ));
    }

    #[tokio::test]
    async fn lock_is_released_on_drop() {
        let dir = tempfile::tempdir().unwrap();
        drop(ProjectLock::acquire(dir.path(), A).await.unwrap());
        assert!(ProjectLock::for_edit(dir.path(), A).is_ok());
        assert!(ProjectLock::acquire(dir.path(), A).await.is_ok());
    }

    #[tokio::test]
    async fn other_project_is_not_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let _held = ProjectLock::acquire(dir.path(), A).await.unwrap();
        assert!(ProjectLock::acquire(dir.path(), B).await.is_ok());
    }

    #[tokio::test]
    async fn short_probe_does_not_refuse_a_starting_run() {
        let dir = tempfile::tempdir().unwrap();
        let probe = ProjectLock::for_edit(dir.path(), A).unwrap();
        // Another edit at the same moment is fine.
        assert!(ProjectLock::for_edit(dir.path(), A).is_ok());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            drop(probe);
        });
        assert!(ProjectLock::acquire(dir.path(), A).await.is_ok());
    }

    #[tokio::test]
    async fn an_export_and_the_corrections_exclude_each_other() {
        let dir = tempfile::tempdir().unwrap();
        // The project itself is another lock.
        let _run = ProjectLock::acquire(dir.path(), A).await.unwrap();
        let edit = ProjectLock::against_export(dir.path(), A).unwrap();
        assert!(ProjectLock::against_export(dir.path(), A).is_ok());
        assert!(matches!(
            ProjectLock::for_export(dir.path(), A).await,
            Err(LockError::Busy)
        ));
        drop(edit);
        let export = ProjectLock::for_export(dir.path(), A).await.unwrap();
        assert!(matches!(
            ProjectLock::against_export(dir.path(), A),
            Err(LockError::Busy)
        ));
        assert!(ProjectLock::against_export(dir.path(), B).is_ok());
        drop(export);
        assert!(ProjectLock::against_export(dir.path(), A).is_ok());
    }

    #[tokio::test]
    async fn a_foreign_id_stays_inside_the_locks_folder() {
        let dir = tempfile::tempdir().unwrap();
        let _held = ProjectLock::acquire(dir.path(), "../../escape")
            .await
            .unwrap();
        let files: Vec<_> = std::fs::read_dir(dir.path().join("locks"))
            .unwrap()
            .collect();
        assert_eq!(files.len(), 1);
        assert!(matches!(
            ProjectLock::for_edit(dir.path(), "../../escape"),
            Err(LockError::Busy)
        ));
    }

    #[test]
    fn one_wolf_decryption_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let held = WolfUnpackLock::try_acquire(dir.path()).unwrap();
        assert!(matches!(
            WolfUnpackLock::try_acquire(dir.path()),
            Err(LockError::Busy)
        ));
        drop(held);
        assert!(WolfUnpackLock::try_acquire(dir.path()).is_ok());
    }
}
