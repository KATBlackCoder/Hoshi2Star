//! Ctrl+C stops the command under way, also once an earlier step of the same
//! program has listened to it for a clean stop.
//!
//! A held database keeps `open` waiting (up to 60 s) without a slow game.

use std::process::Stdio;
use std::time::Duration;

use sqlx::Connection;

use crate::terminal::{ended, wait_until, Terminal, PATIENCE};
use crate::wolf::packed_game;
use crate::world::World;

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

#[test]
fn ctrl_c_in_the_menu_stops_the_command_after_a_scan() {
    let world = World::new();
    world.open(&world.game("mz"));
    let other = world.game_named("mv", "other");
    let mut menu = Terminal::menu(&world);
    menu.choose(&["Réglages"], 0);
    // Look for the names.
    menu.pick(&["Changer de projet"], "Plus d'options");
    menu.pick(&["Retour"], "Chercher les noms");
    menu.read(&["Retour"]);
    menu.press("q");
    menu.read(&["Changer de projet"]);
    menu.press("q");
    // Open a game…
    menu.choose(&["Réglages"], 1);
    menu.choose(&["Créer ce dossier", "Retour"], 1);
    menu.answer(&["Dossier du jeu"], other.to_str().unwrap());
    menu.choose(&["Langue du jeu", "zh"], 0);
    let held = hold_database(&world);
    menu.choose(&["Traduire en", "zh"], 0);
    std::thread::sleep(Duration::from_secs(1));
    menu.press("\u{3}");

    assert_eq!(menu.ended(), Some(130));
    drop(held);
}
