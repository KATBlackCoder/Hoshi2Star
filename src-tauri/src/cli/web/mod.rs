//! The page to read and correct the lines, in the browser, served by this
//! program (plan WB, ADR-012).
//!
//! No rule about projects or translations here: the routes call the same
//! functions as the menu and the app, and give their answers in JSON.
//!
//! - `access`: tickets, sessions, and what every request must prove;
//! - `server`: the thread, the routes put together, the headers of every answer;
//! - `answer`: errors, with the codes of `--json`;
//! - `read`, `write`, `names`, `export`: the routes;
//! - `position`, `lines_per_page`: what the page finds again at its next opening;
//! - `link`: what the terminal and the page tell each other;
//! - `page`: the files of the page, inside the program;
//! - `command`: `web`, and what the terminal says when it opens the page.

mod access;
mod answer;
mod command;
mod export;
mod lines_per_page;
pub mod link;
mod names;
mod page;
mod position;
mod read;
mod server;
#[cfg(test)]
mod tests;
mod write;

pub use command::{open_page, web};
pub use server::Server;

use serde::Serialize;

use super::Context;
use crate::core::project_lock::ProjectLock;

/// What the page shows when it opens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// None: the choice of a project.
    pub project_id: Option<String>,
    pub screen: Screen,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    /// The lines, from the last one read.
    #[default]
    Lines,
    ToCorrect,
    PointedOut,
    Names,
    Progress,
}

impl Context {
    /// The lines of a project, or its progress if a run is translating it.
    pub(super) fn target(&self, project_id: Option<String>) -> Target {
        let busy = project_id
            .as_ref()
            .is_some_and(|id| ProjectLock::is_busy(&self.data_dir, id));
        let screen = if busy {
            Screen::Progress
        } else {
            Screen::Lines
        };
        Target { project_id, screen }
    }
}
