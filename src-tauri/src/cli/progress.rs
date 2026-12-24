//! The progress of a long command on stderr: a bar in a terminal, otherwise a
//! line from time to time.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

use crate::cli::output::{padded, Ui};

/// The spinner shows that a long request is still awaited.
const TICK: Duration = Duration::from_millis(120);

pub struct Meter {
    ui: Ui,
    bar: Option<ProgressBar>,
    /// Time between two lines without a terminal.
    interval: Duration,
    printed: Mutex<Instant>,
}

impl Meter {
    pub fn new(ui: &Ui, label: &str, interval: Duration) -> Self {
        let bar = ui.can_draw().then(|| {
            let colours = ui.colours_on_stderr();
            console::set_colors_enabled(colours);
            console::set_colors_enabled_stderr(colours);
            // The label is ours: it holds no brace.
            let template = format!(
                "\n{{spinner:.cyan}} {} {{bar:32.green/dim}}  {{percent}} %\n{{msg}}",
                padded(label, 17)
            );
            let style = ProgressStyle::with_template(&template)
                .unwrap_or_else(|_| ProgressStyle::default_bar())
                .progress_chars("━━─");
            let bar = ProgressBar::with_draw_target(Some(0), ProgressDrawTarget::stderr());
            bar.set_style(style);
            bar.enable_steady_tick(TICK);
            bar
        });
        ui.set_bar(bar.clone());
        Self {
            ui: ui.clone(),
            bar,
            interval,
            printed: Mutex::new(Instant::now()),
        }
    }

    /// `details` goes under the bar; `line` stands alone without a terminal.
    pub fn show(
        &self,
        done: usize,
        total: usize,
        details: impl FnOnce() -> String,
        line: impl FnOnce() -> String,
    ) {
        if let Some(bar) = &self.bar {
            bar.set_length(total as u64);
            bar.set_position(done as u64);
            bar.set_message(details());
            return;
        }
        let mut printed = self.printed.lock().unwrap_or_else(PoisonError::into_inner);
        if printed.elapsed() >= self.interval {
            *printed = Instant::now();
            drop(printed);
            self.ui.notice(&line());
        }
    }

    pub fn is_drawn(&self) -> bool {
        self.bar.is_some()
    }

    /// Take the bar off the screen, before the answer is printed.
    pub fn clear(&self) {
        self.ui.set_bar(None);
        if let Some(bar) = &self.bar {
            bar.finish_and_clear();
        }
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.clear();
    }
}
