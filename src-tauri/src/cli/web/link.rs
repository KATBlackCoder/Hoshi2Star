//! What the terminal and its page tell each other: they run on two threads of
//! the same program.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// The project on which "Do everything" waits for corrections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub project_id: String,
    pub title: String,
}

#[derive(Debug, Default)]
pub struct Link {
    waiting: Mutex<Option<Waiting>>,
    blocked: Mutex<Blocked>,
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
    pub fn wait_for(&self, project: Waiting) -> impl Drop + '_ {
        struct End<'a>(&'a Link);
        impl Drop for End<'_> {
            fn drop(&mut self) {
                *held(&self.0.waiting) = None;
            }
        }
        *held(&self.waiting) = Some(project);
        End(self)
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
        };
        let waiting = link.wait_for(project.clone());
        assert_eq!(link.waiting(), Some(project));
        drop(waiting);
        assert_eq!(link.waiting(), None);
    }
}
