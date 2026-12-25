//! The last line read of each project, in a small file of the data folder:
//! the browser keeps its data by address, and the port changes each time.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::project_lock::file_stem;
use crate::utils::atomic;

#[derive(Serialize, Deserialize)]
struct Position {
    segment: String,
}

/// One file per project: two programs never write over each other's project.
fn path(data_dir: &Path, project_id: &str) -> PathBuf {
    let name = format!("{}.json", file_stem(project_id));
    data_dir.join("web-positions").join(name)
}

/// None without a file, or with one that cannot be read: the page then starts
/// at the first line.
pub fn read(data_dir: &Path, project_id: &str) -> Option<String> {
    let bytes = std::fs::read(path(data_dir, project_id)).ok()?;
    let position: Position = serde_json::from_slice(&bytes).ok()?;
    Some(position.segment)
}

pub fn write(data_dir: &Path, project_id: &str, segment: &str) -> std::io::Result<()> {
    let position = Position {
        segment: segment.to_string(),
    };
    atomic::write(&path(data_dir, project_id), &serde_json::to_vec(&position)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_kept_by_project() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(read(dir.path(), "a"), None);
        write(dir.path(), "a", "s1").unwrap();
        write(dir.path(), "../b", "s2").unwrap();
        write(dir.path(), "a", "s3").unwrap();
        assert_eq!(read(dir.path(), "a").unwrap(), "s3");
        assert_eq!(read(dir.path(), "../b").unwrap(), "s2");
        std::fs::write(path(dir.path(), "a"), "{").unwrap();
        assert_eq!(read(dir.path(), "a"), None);
    }
}
