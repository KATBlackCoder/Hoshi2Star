//! Plan CM: a whole game from the menu, without typing a command.

use std::time::Duration;

use serde_json::Value;

use crate::server::{MockServer, MODEL};
use crate::terminal::{wait_until, Terminal};
use crate::wolf::packed_game;
use crate::world::World;

const PROJECTS: &str = "Quitter";
const ACTIONS: &str = "Changer de projet";
const GO_ON: &str = "Continuer avec le reste ?";
/// Lines of the game `mz`.
const LINES: &str = "34";

/// A game already open, and a server ready to translate it.
fn ready() -> (World, MockServer, String) {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mz"));
    world.use_server(&server);
    (world, server, id)
}

/// The menu, on the actions of the only project.
fn project_menu(world: &World) -> Terminal {
    let mut menu = Terminal::menu(world);
    menu.choose(&[PROJECTS], 0);
    menu
}

fn stats(world: &World, id: &str) -> Value {
    world.data(&["status", id])["stats"].clone()
}

fn settings(world: &World) -> String {
    std::fs::read_to_string(world.data_dir().join("settings.json")).unwrap()
}

/// Lines of the game sent to the server, leaving out the names.
fn lines_sent(server: &MockServer) -> usize {
    let calls = server.calls();
    let lines = calls.iter().filter(|call| !is_glossary(&call.system));
    lines.map(|call| call.texts.len()).sum()
}

fn is_glossary(system: &str) -> bool {
    system.contains("confidence")
}

#[test]
fn a_whole_game_from_its_folder_to_the_zip() {
    let world = World::new();
    let server = MockServer::start();
    world.use_server(&server);
    let game = world.game_named("mz", "Mon Jeu");
    let mut menu = Terminal::menu(&world);

    menu.choose(&[PROJECTS], 0);
    menu.answer(&["Dossier du jeu"], "'~/Mon Jeu'");
    menu.choose(&["Langue du jeu", "zh"], 0);
    // Just under French, the language of the settings.
    menu.choose(&["Traduire en", "zh"], 1);
    let opened = menu.choose(&["Projet créé", "Tout faire", ACTIONS], 0);
    assert!(opened.contains("ja → es"), "{opened}");
    assert!(!opened.contains("hoshi2star-cli"), "{opened}");

    let trial = menu.choose(&["Lignes de l'essai", "Texte 1", GO_ON, "Non"], 0);
    assert!(trial.contains("セーブしますか？"), "{trial}");
    let zip = game.join("hoshi2star.zip");
    assert!(!zip.exists());
    menu.read(&["Terminé", zip.to_str().unwrap(), ACTIONS]);

    assert!(zip.is_file());
    let project = world.data(&["list"])["projects"][0].clone();
    assert_eq!(project["sourceLang"], "ja");
    assert_eq!(project["targetLang"], "es");
    assert_eq!(project["stats"]["untranslatedCount"], 0);

    // Once more: a new zip, without a request.
    let calls = server.calls().len();
    std::fs::remove_file(&zip).unwrap();
    menu.press("\r");
    let again = menu.read(&["Terminé", ACTIONS]);
    assert!(!again.contains(GO_ON), "{again}");
    assert!(zip.is_file());
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_no_after_the_trial_keeps_it() {
    let (world, server, id) = ready();
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.choose(&[GO_ON, "Non"], 1);
    menu.read(&["Arrêté", ACTIONS]);
    let sent = lines_sent(&server);
    assert_eq!(sent, 20);
    let left = stats(&world, &id)["untranslatedCount"].as_i64().unwrap();
    assert!((1..=14).contains(&left), "{left}");

    menu.press("\r");
    let rest = menu.read(&["Terminé", ACTIONS]);
    assert!(!rest.contains(GO_ON), "{rest}");
    assert_eq!(lines_sent(&server) - sent, left as usize);
    assert_eq!(stats(&world, &id)["untranslatedCount"], 0);
}

/// Ctrl+C comes after three commands that have already listened to it.
#[test]
fn ctrl_c_stops_the_sequence_and_it_goes_on_later() {
    let (world, server, id) = ready();
    world.data(&["config", "set", "profile", "eco", "batch_size", "4"]);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.read(&[GO_ON, "Non"]);
    server.slow_down(Duration::from_millis(700));
    let sent = lines_sent(&server);
    menu.press("\r");
    wait_until("a request of the rest", || lines_sent(&server) > sent);
    menu.press("\u{3}");
    let stopped = menu.read(&["Arrêté à ta demande", ACTIONS]);
    assert!(!stopped.contains("→ Contrôler"), "{stopped}");

    let left = stats(&world, &id)["untranslatedCount"].as_i64().unwrap();
    assert!((1..14).contains(&left), "{left}");
    server.slow_down(Duration::ZERO);
    let sent = lines_sent(&server);
    menu.press("\r");
    let rest = menu.read(&["Terminé", ACTIONS]);
    assert!(!rest.contains(GO_ON), "{rest}");
    assert_eq!(lines_sent(&server) - sent, left as usize);
    assert_eq!(stats(&world, &id)["untranslatedCount"], 0);
}

#[test]
fn nothing_starts_without_the_server_or_its_model() {
    let (world, server, id) = ready();
    world.data(&["config", "set", "model", "absent"]);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.read(&["absent, n'est pas sur le serveur", "Réglages", ACTIONS]);

    // Nothing listens on this port.
    world.data(&[
        "config",
        "set",
        "provider",
        "ollama",
        "url",
        "http://127.0.0.1:9/v1",
    ]);
    menu.press("\r");
    let silent = menu.read(&["ne répond pas", "Démarre Ollama", ACTIONS]);
    assert!(!silent.contains("→ Chercher"), "{silent}");
    assert_eq!(server.calls().len(), 0);
    assert_eq!(stats(&world, &id)["translatedCount"], 0);
}

#[test]
fn a_critical_line_stops_before_the_export() {
    let (world, server, id) = ready();
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE segments SET target_text = 'Or perdu.' \
         WHERE source_text LIKE '%\\V[1]%'",
    );
    let calls = server.calls().len();
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.read(&[
        "Arrêté avant l'export",
        "1 ligne avec une erreur critique",
        "dans l'app",
        ACTIONS,
    ]);
    assert!(!world.path().join("mz/hoshi2star.zip").exists());
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_name_in_failure_stops_before_the_lines() {
    let (world, server, id) = ready();
    // Copied from the source: refused by the engine.
    server.answer("案内人", "案内人");
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.read(&["1 nom sans traduction", "dans l'app", ACTIONS]);
    assert_eq!(lines_sent(&server), 0);

    // Written by the user, as the app would.
    world.data(&["glossary", "edit", &id, "案内人", "--target", "Guide"]);
    menu.press("\r");
    menu.read(&[GO_ON, "Non"]);
}

#[test]
fn a_server_and_its_model_are_chosen_in_the_settings() {
    let world = World::new();
    let server = MockServer::start();
    world.data(&["config", "set", "theme", "light"]);
    let before = settings(&world);
    let mut menu = Terminal::menu(&world);

    // A silent server changes nothing.
    menu.choose(&[PROJECTS], 1);
    menu.choose(&["Quel serveur ?", "Ne rien changer"], 0);
    menu.choose(&["Quelle adresse ?", "une autre adresse"], 1);
    menu.answer(&["Adresse du serveur"], "http://127.0.0.1:9/v1");
    menu.read(&["Démarre Ollama", "n'ont pas changé", PROJECTS]);
    assert_eq!(settings(&world), before);

    // Another server: its address, then one of its models. A key is refused.
    menu.press("\u{1b}[B\r");
    menu.choose(&["Quel serveur ?", "Ne rien changer"], 4);
    menu.answer(&["Adresse du serveur"], "https://u:sk-secret@hote/v1");
    menu.answer(&["HOSHI2STAR_API_KEY", "Adresse du serveur"], &server.url());
    menu.choose(&["Quel modèle ?", MODEL, "Ne rien changer"], 0);
    menu.read(&["Réglages enregistrés", PROJECTS]);

    let saved: Value = serde_json::from_str(&settings(&world)).unwrap();
    assert_eq!(saved["provider_id"], "custom");
    assert_eq!(saved["provider_url"], server.url());
    assert_eq!(saved["provider_model"], MODEL);
    assert_eq!(saved["theme"], "light");
}

#[test]
fn a_packed_game_is_decrypted_only_after_a_yes() {
    let world = World::new();
    let game = packed_game(&world, "こんにちは、旅の人");
    let mut menu = Terminal::menu(&world);
    let mut open = |down| {
        menu.choose(&[PROJECTS], 0);
        menu.answer(&["Dossier du jeu"], &format!("\"{}\"", game.display()));
        menu.choose(&["Langue du jeu", "zh"], 0);
        menu.choose(&["Traduire en", "zh"], 0);
        let warned = menu.choose(&["copie", "Déchiffrer ce dossier ?", "Non"], down);
        assert!(!warned.contains("--unpack"), "{warned}");
    };
    // The suggestion is no: the game is as packed as before the second time.
    open(0);
    open(1);
    menu.read(&["Projet créé", ACTIONS]);
    assert!(game.join("Hoshi2Star-archives/Data/MapData.wolf").is_file());
}

#[test]
fn a_known_game_keeps_its_languages() {
    let world = World::new();
    let game = world.game("mz");
    world.data(&["open", game.to_str().unwrap(), "--to", "en"]);
    let mut menu = Terminal::menu(&world);
    menu.choose(&[PROJECTS], 1);
    menu.answer(&["Dossier du jeu"], game.to_str().unwrap());
    menu.choose(&["Langue du jeu", "zh"], 0);
    menu.choose(&["Traduire en", "zh"], 0);
    menu.choose(&["d'autres langues", "ja → en", "Rouvrir", "Non"], 0);
    menu.read(&["rouvert", LINES, ACTIONS]);
}
