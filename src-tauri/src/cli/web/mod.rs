//! The page to read and correct the lines, in the browser, served by this
//! program (plan WB, ADR-012).
//!
//! No rule about projects or translations here: the routes call the same
//! functions as the menu and the app, and give their answers in JSON.
//!
//! - `access`: tickets, sessions, and what every request must prove;
//! - `server`: the thread, the routes put together, the headers of every answer;
//! - `answer`: errors, with the codes of `--json`;
//! - `read`, `write`: the routes;
//! - `position`: the last line read of each project;
//! - `link`: what the terminal and the page tell each other;
//! - `page`: the files of the page, inside the program.

mod access;
mod answer;
pub mod link;
mod page;
mod position;
mod read;
mod server;
#[cfg(test)]
mod tests;
mod write;

use serde::Serialize;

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
    Progress,
}
