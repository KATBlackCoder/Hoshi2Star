//! How many lines the page shows at a time, in a small file of the data
//! folder: as for the last line read, the browser would forget it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::utils::atomic;

/// Never all the lines: the page would become slow (WB-D16).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "usize", into = "usize")]
pub enum LinesPerPage {
    P25,
    #[default]
    P50,
    P100,
    P200,
}

/// Most lines in one answer: the longest page.
pub const MOST: usize = 200;

impl From<LinesPerPage> for usize {
    fn from(lines: LinesPerPage) -> Self {
        match lines {
            LinesPerPage::P25 => 25,
            LinesPerPage::P50 => 50,
            LinesPerPage::P100 => 100,
            LinesPerPage::P200 => MOST,
        }
    }
}

impl TryFrom<usize> for LinesPerPage {
    type Error = &'static str;

    fn try_from(lines: usize) -> Result<Self, Self::Error> {
        [Self::P25, Self::P50, Self::P100, Self::P200]
            .into_iter()
            .find(|choice| usize::from(*choice) == lines)
            .ok_or("25, 50, 100 or 200 lines per page")
    }
}

fn path(data_dir: &Path) -> PathBuf {
    data_dir.join("web-lines-per-page.json")
}

/// The first choice without a file, or with one that cannot be read.
pub fn read(data_dir: &Path) -> LinesPerPage {
    std::fs::read(path(data_dir))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn write(data_dir: &Path, lines: LinesPerPage) -> std::io::Result<()> {
    atomic::write(&path(data_dir), &serde_json::to_vec(&lines)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_kept_and_anything_else_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(read(dir.path()), LinesPerPage::P50);
        write(dir.path(), LinesPerPage::P200).unwrap();
        assert_eq!(read(dir.path()), LinesPerPage::P200);
        for wrong in ["{", "20000", "\"200\""] {
            std::fs::write(path(dir.path()), wrong).unwrap();
            assert_eq!(read(dir.path()), LinesPerPage::P50, "{wrong}");
        }
    }
}
