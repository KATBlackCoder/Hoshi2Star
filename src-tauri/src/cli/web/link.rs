//! What the terminal and its page tell each other: they run on two threads of
//! the same program.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::Screen;

/// The project on which the terminal waits, and what for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub project_id: String,
    pub title: String,
    /// Where the work is.
    pub screen: Screen,
}

/// A name whose translation was written in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Renamed {
    entry_id: String,
    /// Its translation before the first change; none if it had none.
    before: Option<String>,
}

/// The terminal waits, until this is dropped.
pub struct WaitingFor<'a>(&'a Link);

impl Drop for WaitingFor<'_> {
    fn drop(&mut self) {
        *held(&self.0.waiting) = None;
    }
}

#[derive(Debug, Default)]
pub struct Link {
    waiting: Mutex<Option<Waiting>>,
    blocked: Mutex<Blocked>,
    /// By project, in the order of the changes, until the terminal has asked
    /// what to do with their lines.
    renamed: Mutex<HashMap<String, Vec<Renamed>>>,
}

/// Lines that prevent the export of the project of the menu, once counted.
#[derive(Debug, Default)]
struct Blocked {
    count: Option<usize>,
    /// Goes up at each change: a count started before one is not kept.
    changes: u64,
}

/// A count that began, before any line was read.
#[derive(Debug, Clone, Copy)]
pub struct Counting(u64);

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Link {
    pub fn waiting(&self) -> Option<Waiting> {
        held(&self.waiting).clone()
    }

    /// The terminal waits until the returned value is dropped.
    pub fn wait_for(&self, project: Waiting) -> WaitingFor<'_> {
        *held(&self.waiting) = Some(project);
        WaitingFor(self)
    }

    pub fn blocked(&self) -> Option<usize> {
        held(&self.blocked).count
    }

    pub fn counting(&self) -> Counting {
        Counting(held(&self.blocked).changes)
    }

    /// Keep a count, unless a line was written while it was being made.
    pub fn counted(&self, counting: Counting, count: usize) {
        let mut blocked = held(&self.blocked);
        if blocked.changes == counting.0 {
            blocked.count = Some(count);
        }
    }

    /// A line may have changed: no old count is ever shown.
    pub fn forget_blocked(&self) {
        let mut blocked = held(&self.blocked);
        blocked.count = None;
        blocked.changes += 1;
    }

    /// The translation of a name went from `before` to `after`. One put back as
    /// it was has nothing to ask for.
    pub fn rename(&self, project_id: &str, entry_id: &str, before: Option<&str>, after: &str) {
        let mut renamed = held(&self.renamed);
        let names = renamed.entry(project_id.to_string()).or_default();
        match names.iter().position(|name| name.entry_id == entry_id) {
            Some(place) if names[place].before.as_deref() == Some(after) => {
                names.remove(place);
            }
            Some(_) => {}
            None => names.push(Renamed {
                entry_id: entry_id.to_string(),
                before: before.map(str::to_string),
            }),
        }
    }

    /// The entries whose lines the terminal has not asked about yet.
    pub fn renamed(&self, project_id: &str) -> Vec<String> {
        let renamed = held(&self.renamed);
        let names = renamed.get(project_id).into_iter().flatten();
        names.map(|name| name.entry_id.clone()).collect()
    }

    /// The projects that have some.
    pub fn renamed_projects(&self) -> Vec<String> {
        let renamed = held(&self.renamed);
        let mut projects: Vec<String> = renamed
            .iter()
            .filter(|(_, names)| !names.is_empty())
            .map(|(project, _)| project.clone())
            .collect();
        projects.sort();
        projects
    }

    /// Its lines are settled, or it is no longer in service.
    pub fn forget_renamed(&self, project_id: &str, entry_id: &str) {
        if let Some(names) = held(&self.renamed).get_mut(project_id) {
            names.retain(|name| name.entry_id != entry_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_made_during_a_correction_is_not_kept() {
        let link = Link::default();
        let counting = link.counting();
        link.counted(counting, 3);
        assert_eq!(link.blocked(), Some(3));
        let counting = link.counting();
        link.forget_blocked();
        link.counted(counting, 3);
        assert_eq!(link.blocked(), None);
    }

    #[test]
    fn the_terminal_stops_waiting_whatever_ends_the_question() {
        let link = Link::default();
        let project = Waiting {
            project_id: "a".into(),
            title: "A".into(),
            screen: Screen::ToCorrect,
        };
        let waiting = link.wait_for(project.clone());
        assert_eq!(link.waiting(), Some(project));
        drop(waiting);
        assert_eq!(link.waiting(), None);
    }

    #[test]
    fn a_name_put_back_as_it_was_is_forgotten() {
        let link = Link::default();
        link.rename("p", "rin", Some("Lynn"), "Rin");
        link.rename("p", "aoi", None, "Aoi");
        link.rename("p", "rin", Some("Rin"), "Rinne");
        assert_eq!(link.renamed("p"), ["rin", "aoi"]);
        assert!(link.renamed("other").is_empty());
        link.rename("p", "rin", Some("Rinne"), "Lynn");
        assert_eq!(link.renamed("p"), ["aoi"]);
        link.forget_renamed("p", "aoi");
        assert!(link.renamed("p").is_empty());
    }
}
