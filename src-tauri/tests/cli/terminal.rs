//! The real program in a real terminal, given by `script` (util-linux).

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::world::World;

pub const PATIENCE: Duration = Duration::from_secs(20);
/// Far below the time the database is waited for.
const PROMPT: Duration = Duration::from_secs(5);

const DOWN: &str = "\u{1b}[B";

/// The menu, its keyboard and what it has shown since the last answer.
pub struct Terminal {
    child: Child,
    keys: ChildStdin,
    screen: Arc<Mutex<String>>,
}

impl Terminal {
    /// Start the program without a command: it shows its menu. The only folder
    /// of its `PATH` is `bin`, so that an Ollama of this computer is not seen.
    pub fn menu(world: &World) -> Self {
        let program = format!(
            "PATH={} {} --data-dir {}",
            world.path().join("bin").display(),
            env!("CARGO_BIN_EXE_hoshi2star-cli"),
            world.data_dir().display()
        );
        let mut child = std::process::Command::new("script")
            .args(["-q", "-e", "-c", &program, "/dev/null"])
            .current_dir(world.path())
            .env("TERM", "xterm")
            .env("SHELL", "/bin/sh")
            .env("HOME", world.path())
            .env("NO_PROXY", "127.0.0.1,localhost")
            .env_remove("HOSHI2STAR_API_KEY")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR_FORCE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("`script` is needed (package util-linux or bsdutils)");
        let keys = child.stdin.take().unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let screen = Arc::new(Mutex::new(String::new()));
        let seen = Arc::clone(&screen);
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            // Whole characters only: a read may end in the middle of one.
            let mut bytes = Vec::new();
            while let Ok(size @ 1..) = stdout.read(&mut buffer) {
                bytes.extend_from_slice(&buffer[..size]);
                let whole = match std::str::from_utf8(&bytes) {
                    Err(error) if error.error_len().is_none() => error.valid_up_to(),
                    _ => bytes.len(),
                };
                let text: Vec<u8> = bytes.drain(..whole).collect();
                let text = String::from_utf8_lossy(&text);
                seen.lock().unwrap().push_str(&text);
            }
        });
        Self {
            child,
            keys,
            screen,
        }
    }

    /// Wait for texts, in this order. Returns what was shown since the last
    /// answer, and forgets it.
    pub fn read(&self, texts: &[&str]) -> String {
        let started = Instant::now();
        let shown = |screen: &str| {
            let mut rest = screen;
            texts.iter().all(|text| match rest.split_once(text) {
                Some((_, after)) => {
                    rest = after;
                    true
                }
                None => false,
            })
        };
        while !shown(&self.screen.lock().unwrap()) {
            assert!(
                started.elapsed() < PATIENCE,
                "never shown: {texts:?}, but: {}",
                self.screen.lock().unwrap()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        // The end of the list, and the keyboard listened to.
        std::thread::sleep(Duration::from_millis(200));
        std::mem::take(&mut self.screen.lock().unwrap())
    }

    pub fn press(&mut self, keys: &str) {
        self.keys.write_all(keys.as_bytes()).unwrap();
        self.keys.flush().unwrap();
    }

    /// Wait for a list, then choose the line `down` lines under the first
    /// suggestion.
    pub fn choose(&mut self, texts: &[&str], down: usize) -> String {
        let shown = self.read(texts);
        self.press(&format!("{}\r", DOWN.repeat(down)));
        shown
    }

    /// Wait for a question, then type an answer.
    pub fn answer(&mut self, texts: &[&str], answer: &str) -> String {
        let shown = self.read(texts);
        self.press(&format!("{answer}\r"));
        shown
    }

    /// The exit code, unless the program is still there after `PROMPT`.
    pub fn ended(&mut self) -> Option<i32> {
        ended(&mut self.child)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The exit code, unless the program is still there after `PROMPT`.
pub fn ended(child: &mut Child) -> Option<i32> {
    let started = Instant::now();
    while started.elapsed() < PROMPT {
        if let Some(status) = child.try_wait().unwrap() {
            return Some(status.code().unwrap_or(-1));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    None
}
