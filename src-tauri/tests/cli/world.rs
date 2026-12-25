//! One temporary installation: a data folder, games, and the program.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use serde_json::Value;

use crate::server::{MockServer, MODEL};

pub struct World {
    dir: tempfile::TempDir,
}

/// What one command left behind.
#[derive(Debug)]
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// The JSON object on stdout: exactly one, whatever the outcome.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout)
            .unwrap_or_else(|error| panic!("stdout is not one JSON object ({error}): {self:#?}"))
    }

    pub fn error_code(&self) -> String {
        let json = self.json();
        assert_eq!(json["ok"], false, "{self:#?}");
        json["error"]["code"].as_str().unwrap().to_string()
    }
}

impl World {
    pub fn new() -> Self {
        let world = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        std::fs::create_dir(world.data_dir()).unwrap();
        world
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn data_dir(&self) -> PathBuf {
        self.path().join("data")
    }

    /// A private copy of a synthetic game.
    pub fn game(&self, fixture: &str) -> PathBuf {
        self.game_named(fixture, fixture)
    }

    pub fn game_named(&self, fixture: &str, folder: &str) -> PathBuf {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/mv_mz")
            .join(fixture);
        let target = self.path().join(folder);
        copy_dir(&source, &target);
        target.canonicalize().unwrap()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_hoshi2star-cli"));
        command
            .arg("--data-dir")
            .arg(self.data_dir())
            .args(args)
            .current_dir(self.path())
            .env_remove("HOSHI2STAR_API_KEY")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("NO_PROXY", "127.0.0.1,localhost")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    pub fn run(&self, args: &[&str]) -> Run {
        finish(self.command(args).spawn().unwrap())
    }

    /// The command with `--json`, which must succeed.
    pub fn data(&self, args: &[&str]) -> Value {
        let run = self.run_json(args);
        assert_eq!(run.code, 0, "{args:?}: {run:#?}");
        run.json()["data"].clone()
    }

    pub fn run_json(&self, args: &[&str]) -> Run {
        self.run(&[&["--json"], args].concat())
    }

    pub fn run_with_input(&self, args: &[&str], input: &str) -> Run {
        let mut child = self.command(args).stdin(Stdio::piped()).spawn().unwrap();
        // Closed right away when the program refuses before reading.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        finish(child)
    }

    /// Open `game` and return the id of its project.
    pub fn open(&self, game: &Path) -> String {
        self.data(&["open", game.to_str().unwrap()])["project"]["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Point the settings at `server`.
    pub fn use_server(&self, server: &MockServer) {
        self.data(&[
            "config",
            "set",
            "provider",
            "custom",
            "url",
            &server.url(),
            "model",
            MODEL,
        ]);
    }

    /// Point the settings at an Ollama on this computer, whatever is on `port`.
    pub fn use_ollama(&self, port: u16, model: &str) {
        let url = format!("http://127.0.0.1:{port}/v1");
        let pairs = ["provider", "ollama", "url", &url, "model", model];
        self.data(&[&["config", "set"], &pairs[..]].concat());
    }

    /// Rows of the database, read as another program would.
    pub fn query(&self, sql: &str) -> Vec<String> {
        let path = self.data_dir().join("hoshi2star.db");
        block_on(async {
            let options = sqlx::sqlite::SqliteConnectOptions::new().filename(path);
            let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
            let rows = sqlx::query_scalar(sql).fetch_all(&pool).await.unwrap();
            pool.close().await;
            rows
        })
    }

    pub fn execute(&self, sql: &str) {
        let path = self.data_dir().join("hoshi2star.db");
        block_on(async {
            let options = sqlx::sqlite::SqliteConnectOptions::new().filename(path);
            let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
            sqlx::query(sql).execute(&pool).await.unwrap();
            pool.close().await;
        });
    }
}

pub fn finish(child: Child) -> Run {
    let output = child.wait_with_output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

fn copy_dir(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let to = target.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}
