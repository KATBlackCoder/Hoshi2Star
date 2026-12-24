//! Ctrl+C stops the command under way, also once an earlier step of the same
//! program has listened to it for a clean stop.
//!
//! A held database keeps `open` waiting (up to 60 s) without a slow game.

use std::io::{Read, Write};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sqlx::Connection;

use crate::wolf::packed_game;
use crate::world::World;

const PATIENCE: Duration = Duration::from_secs(20);
/// Far below the time the database is waited for.
const PROMPT: Duration = Duration::from_secs(5);

/// The database, held for writing until dropped.
struct HeldDatabase {
    _connection: sqlx::SqliteConnection,
    _runtime: tokio::runtime::Runtime,
}

fn hold_database(world: &World) -> HeldDatabase {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(world.data_dir().join("hoshi2star.db"))
        .busy_timeout(PATIENCE);
    let connection = runtime.block_on(async {
        let mut connection = sqlx::SqliteConnection::connect_with(&options)
            .await
            .unwrap();
        sqlx::query("BEGIN IMMEDIATE")
            .execute(&mut connection)
            .await
            .unwrap();
        connection
    });
    HeldDatabase {
        _connection: connection,
        _runtime: runtime,
    }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The exit code, unless the program is still there after `PROMPT`.
fn ended(child: &mut Child) -> Option<i32> {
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

#[test]
fn ctrl_c_stops_an_opening_after_its_decryption() {
    let world = World::new();
    world.open(&world.game("mz")); // The database exists.
    let game = packed_game(&world, "こんにちは、旅の人");
    let _held = hold_database(&world);
    let mut child = world
        .command(&["open", game.to_str().unwrap(), "--unpack"])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let moved = game.join("Hoshi2Star-archives/Data/MapData.wolf");
    wait_until("the decryption", || moved.is_file());
    std::thread::sleep(Duration::from_secs(1));

    let interrupted = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(interrupted.success());

    assert_eq!(ended(&mut child), Some(130));
}

/// `script` (util-linux) gives the program a real terminal.
#[test]
fn ctrl_c_in_the_menu_stops_the_command_after_a_scan() {
    let world = World::new();
    world.open(&world.game("mz"));
    let other = world.game_named("mv", "other");
    let program = format!(
        "{} --data-dir {}",
        env!("CARGO_BIN_EXE_hoshi2star-cli"),
        world.data_dir().display()
    );
    let mut child = std::process::Command::new("script")
        .args(["-q", "-e", "-c", &program, "/dev/null"])
        .env("TERM", "xterm")
        .env("SHELL", "/bin/sh")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("`script` is needed (package util-linux or bsdutils)");
    let mut keys = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let screen = Arc::new(Mutex::new(String::new()));
    let seen = Arc::clone(&screen);
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(size @ 1..) = stdout.read(&mut buffer) {
            seen.lock()
                .unwrap()
                .push_str(&String::from_utf8_lossy(&buffer[..size]));
        }
    });
    // Wait for texts, in this order, then answer.
    let mut press = |texts: &[&str], answer: &str| {
        wait_until(texts[0], || {
            let screen = screen.lock().unwrap();
            let mut rest = screen.as_str();
            texts.iter().all(|text| match rest.split_once(text) {
                Some((_, after)) => {
                    rest = after;
                    true
                }
                None => false,
            })
        });
        std::thread::sleep(Duration::from_millis(200));
        screen.lock().unwrap().clear();
        keys.write_all(answer.as_bytes()).unwrap();
        keys.flush().unwrap();
    };
    const DOWN: &str = "\u{1b}[B";
    press(&["Quitter"], "\r");
    // Look for the names.
    press(&["Changer de projet"], &format!("{DOWN}{DOWN}\r"));
    press(&["glossary translate", "Changer de projet"], "q");
    // Open a game…
    press(&["Quitter"], &format!("{DOWN}\r"));
    let held = hold_database(&world);
    press(&["Dossier du jeu"], &format!("{}\r", other.display()));
    std::thread::sleep(Duration::from_secs(1));
    keys.write_all(b"\x03").unwrap();
    keys.flush().unwrap();

    assert_eq!(ended(&mut child), Some(130));
    drop(held);
}
