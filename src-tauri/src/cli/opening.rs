//! Open something with the programs of the system: a folder in the file
//! manager, an address in the browser. What is opened is an argument: no shell
//! reads it.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::cli::API_KEY_VARIABLE;

/// A program that has not failed by then is open.
const PATIENCE: Duration = Duration::from_millis(1500);

/// Whether `folder` is open in the file manager.
pub fn folder(folder: &Path) -> bool {
    let mut command = Command::new(if cfg!(target_os = "windows") {
        "explorer"
    } else {
        opener()
    });
    command.arg(folder);
    // The one of Windows also says 1 when all is well.
    open(command, cfg!(target_os = "windows"))
}

/// Whether `address` is open in the browser.
pub fn address(address: &str) -> bool {
    let mut command;
    if cfg!(target_os = "windows") {
        command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
    } else {
        command = Command::new(opener());
    }
    command.arg(address);
    open(command, false)
}

fn opener() -> &'static str {
    if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    }
}

/// Start `command` without waiting for what it opens to be closed.
fn open(mut command: Command, any_code: bool) -> bool {
    if cfg!(not(any(target_os = "windows", target_os = "macos"))) {
        // Without a screen, it would look for a browser in this terminal.
        let has_screen = ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()));
        if !has_screen {
            return false;
        }
    }
    command
        .env_remove(API_KEY_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Ctrl+C in this terminal is not for it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        match child.try_wait() {
            Ok(Some(status)) => return status.success() || any_code,
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
    // Still open: its end is waited for elsewhere.
    std::thread::spawn(move || child.wait());
    true
}
