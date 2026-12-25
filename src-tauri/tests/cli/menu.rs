//! Plan CM: a whole game from the menu, without typing a command.

use std::time::Duration;

use serde_json::Value;

use crate::server::{Download, MockServer, MODEL};
use crate::terminal::{wait_until, Terminal};
use crate::wolf::packed_game;
use crate::world::World;

const PROJECTS: &str = "Réglages (serveur";
const ACTIONS: &str = "Changer de projet";
const HOW_MANY: &str = "à traduire. Combien ?";
const CHOOSE: &str = "Choisir un nombre";
const NUMBER: &str = "Combien de lignes ?";
/// The last line of the question, first and after a batch.
const BACK: &str = "Retour";
const STOP: &str = "S'arrêter là";
const BATCH: &str = "Lignes de ce lot";
/// Nothing listens on this port.
const SILENT: u16 = 9;
const BEST: &str = "gemma4:e4b";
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

/// From "Open a game…", without a games folder, to the path of a game.
fn other_folder(menu: &mut Terminal) {
    menu.choose(&["Ce dossier n'existe pas", "Créer ce dossier", BACK], 1);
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
    other_folder(&mut menu);
    menu.answer(&["Dossier du jeu"], "'~/Mon Jeu'");
    menu.choose(&["Langue du jeu", "zh"], 0);
    // Just under French, the language of the settings.
    menu.choose(&["Traduire en", "zh"], 1);
    let opened = menu.choose(&["Projet créé", "Tout faire", ACTIONS], 0);
    assert!(opened.contains("ja → es"), "{opened}");
    assert!(!opened.contains("hoshi2star-cli"), "{opened}");

    menu.choose(&["34 lignes à traduire", BACK], 0);
    let zip = game.join("hoshi2star.zip");
    assert!(!zip.exists());
    let end = menu.read(&["Terminé", zip.to_str().unwrap(), ACTIONS]);
    assert!(!end.contains(CHOOSE), "{end}");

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
    assert!(!again.contains(HOW_MANY), "{again}");
    assert!(zip.is_file());
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_number_of_lines_then_a_stop_then_the_rest() {
    let (world, server, id) = ready();
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.choose(&["34 lignes à traduire", BACK], 1);
    menu.answer(&[NUMBER], "0");
    for refused in ["-3", "dix", "4"] {
        menu.answer(&["un nombre entier, à partir de 1", NUMBER], refused);
    }
    let first = menu.read(&[BATCH, HOW_MANY, STOP]);
    assert_eq!(lines_sent(&server), 4);
    let left = |world: &World| stats(world, &id)["untranslatedCount"].as_i64().unwrap();
    let written = |world: &World| {
        world.query("SELECT target_text FROM segments WHERE target_text != '' ORDER BY target_text")
    };
    let batch = written(&world);
    assert_eq!(batch.len() as i64, 34 - left(&world));
    assert!(first.contains(&format!("{} lignes à traduire", left(&world))));
    for line in &batch {
        assert!(first.contains(line.as_str()), "{line}: {first}");
    }

    // The next batch: its lines, and not those of the first.
    menu.press("\u{1b}[B\r");
    menu.answer(&[NUMBER], "3");
    let second = menu.choose(&[BATCH, HOW_MANY, STOP], 2);
    let new: Vec<String> = written(&world)
        .into_iter()
        .filter(|line| !batch.contains(line))
        .collect();
    assert!(!new.is_empty());
    let shown = |line: &str| second.contains(&format!("{line}\r\n"));
    assert!(new.iter().all(|line| shown(line)), "{new:?}: {second}");
    assert!(!batch.iter().any(|line| shown(line)), "{batch:?}: {second}");
    menu.read(&["Arrêté ici", ACTIONS]);

    // Nothing is remembered: the question comes back, for what is left. A
    // number above it is everything.
    let sent = lines_sent(&server);
    let rest = left(&world);
    menu.press("\r");
    menu.choose(&[&format!("{rest} lignes à traduire"), BACK], 1);
    menu.answer(&[NUMBER], "500");
    let end = menu.read(&["Terminé", ACTIONS]);
    assert!(!end.contains(BATCH), "{end}");
    assert_eq!(lines_sent(&server) - sent, rest as usize);
    assert_eq!(left(&world), 0);
}

#[test]
fn a_number_of_lines_without_the_other_steps() {
    let (world, server, id) = ready();
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 6);
    menu.answer(&[NUMBER], "2");
    let shown = menu.read(&["2 traduites", ACTIONS]);
    assert!(!shown.contains("→ Contrôler"), "{shown}");
    assert_eq!(server.calls().len(), 1);
    assert_eq!(lines_sent(&server), 2);
    assert!(stats(&world, &id)["untranslatedCount"].as_i64().unwrap() > 0);
}

/// Ctrl+C comes after commands that have already listened to it.
#[test]
fn ctrl_c_stops_the_sequence_and_it_goes_on_later() {
    let (world, server, id) = ready();
    world.data(&["config", "set", "profile", "eco", "batch_size", "4"]);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.choose(&[HOW_MANY, BACK], 1);
    menu.answer(&[NUMBER], "8");
    menu.read(&[BATCH, HOW_MANY, STOP]);
    server.slow_down(Duration::from_millis(700));
    let sent = lines_sent(&server);
    menu.press("\r");
    wait_until("a request of the rest", || lines_sent(&server) > sent);
    menu.press("\u{3}");
    let stopped = menu.read(&["Arrêté à ta demande", ACTIONS]);
    assert!(!stopped.contains("→ Contrôler"), "{stopped}");

    let left = stats(&world, &id)["untranslatedCount"].as_i64().unwrap();
    assert!((1..26).contains(&left), "{left}");
    server.slow_down(Duration::ZERO);
    let sent = lines_sent(&server);
    menu.press("\r");
    menu.choose(&[HOW_MANY, BACK], 0);
    menu.read(&["Terminé", ACTIONS]);
    assert_eq!(lines_sent(&server) - sent, left as usize);
    assert_eq!(stats(&world, &id)["untranslatedCount"], 0);
}

/// Without this, an impatient Enter would answer "translate everything".
#[test]
fn a_key_typed_during_a_step_answers_nothing() {
    let (world, server, _) = ready();
    server.slow_down(Duration::from_millis(1500));
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    wait_until("the names are asked", || !server.calls().is_empty());
    menu.press("\r\r");
    menu.read(&[HOW_MANY, BACK]);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(lines_sent(&server), 0);
    // The question still listens.
    server.slow_down(Duration::ZERO);
    menu.press("\r");
    menu.read(&["Terminé", ACTIONS]);
}

#[test]
fn nothing_starts_without_the_server_or_its_model() {
    let (world, server, id) = ready();
    world.data(&["config", "set", "model", "absent"]);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    // A model of the server, another server, or back. No download here.
    let absent = menu.choose(
        &["absent, n'est pas sur le serveur", "Quel modèle ?", BACK],
        2,
    );
    assert!(!absent.contains("Télécharger"), "{absent}");
    menu.read(&[ACTIONS]);

    world.use_ollama(SILENT, BEST);
    menu.press("\r");
    let silent = menu.choose(&["pas trouvé", "Que faire ?", BACK], 2);
    assert!(!silent.contains("→ Chercher"), "{silent}");
    menu.read(&[ACTIONS]);
    assert_eq!(server.calls().len(), 0);
    assert_eq!(stats(&world, &id)["translatedCount"], 0);

    // Another server, from there: its model is chosen and the work starts.
    menu.press("\r");
    menu.choose(&["Que faire ?", BACK], 1);
    menu.choose(&["Quel serveur ?", "Ne rien changer"], 4);
    menu.answer(&["Adresse du serveur"], &server.url());
    menu.choose(&["Quel modèle ?", "Ne rien changer"], 0);
    menu.read(&["Réglages enregistrés", "→ Chercher", HOW_MANY, BACK]);
}

#[test]
fn the_first_launch_leads_to_a_downloaded_model() {
    let world = World::new();
    let server = MockServer::start();
    server.list(&[]);
    server.stop();
    world.use_ollama(server.port(), BEST);
    let before = settings(&world);
    let mut menu = Terminal::menu(&world);

    let absent = menu.read(&[
        "Bienvenue",
        "pas trouvé",
        "Que faire ?",
        "Passer cette étape",
    ]);
    assert!(absent.contains("https://ollama.com/download"), "{absent}");
    assert!(absent.contains("C'est fait, réessayer"), "{absent}");
    if cfg!(target_os = "linux") {
        assert!(absent.contains("https://ollama.com/install.sh"), "{absent}");
    }
    // Installed since, but not started.
    let bin = world.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    std::fs::write(bin.join("ollama"), "").unwrap();
    menu.press("\r");
    let stopped = menu.read(&[
        "est installé, mais ne répond pas",
        "ollama serve",
        "Réessayer",
        "Passer",
    ]);
    assert!(!stopped.contains("install.sh"), "{stopped}");

    // Started since, without a model.
    server.restart();
    menu.press("\r");
    let empty = menu.choose(&["n'a aucun modèle", BEST, "gemma4:e2b", "Passer"], 0);
    assert!(empty.contains("environ 6,6 Go"), "{empty}");
    assert!(empty.contains("environ 4,6 Go"), "{empty}");
    // The suggestion is no.
    menu.choose(&["Télécharger gemma4:e4b", "Non"], 0);
    menu.choose(&["n'a aucun modèle", "Passer"], 0);
    assert!(server.downloads().is_empty());
    assert_eq!(settings(&world), before);
    menu.choose(&["Télécharger gemma4:e4b", "Non"], 1);
    menu.read(&[
        "sur 6,6 Go",
        "est téléchargé",
        "Réglages enregistrés",
        PROJECTS,
    ]);
    assert_eq!(server.downloads(), [BEST]);

    // Ready: the next launch asks nothing.
    menu.press("q");
    assert_eq!(menu.ended(), Some(0));
    let ready = Terminal::menu(&world).read(&[PROJECTS]);
    assert!(!ready.contains("Bienvenue"), "{ready}");
}

/// The menu, on the models of an Ollama that only has another one.
fn with_another_model(world: &World, server: &MockServer) -> Terminal {
    world.open(&world.game("mz"));
    server.list(&["other:1"]);
    world.use_ollama(server.port(), BEST);
    let mut menu = project_menu(world);
    menu.choose(&[ACTIONS], 0);
    let list = menu.choose(&["gemma4:e4b, n'est pas", "other:1", BEST, BACK], 1);
    assert!(list.contains("gemma4:e2b"), "{list}");
    menu.choose(&["Télécharger gemma4:e4b", "Non"], 1);
    menu
}

#[test]
fn a_download_stopped_or_failed_changes_nothing() {
    let world = World::new();
    let server = MockServer::start();
    server.download(Download::NeverEnds);
    let mut menu = with_another_model(&world, &server);
    let before = settings(&world);
    menu.read(&["3,3 Go sur 6,6 Go"]);
    menu.press("\u{3}");
    menu.read(&["arrêté à ta demande", "Quel modèle ?", BACK]);
    wait_until("the download is left", || server.download_was_left());
    // Again, now that Ctrl+C has been listened to once.
    menu.press("\u{1b}[B\r");
    menu.choose(&["Télécharger gemma4:e4b", "Non"], 1);
    menu.read(&["3,3 Go sur 6,6 Go"]);
    menu.press("\u{3}");
    menu.read(&["arrêté à ta demande", "Quel modèle ?", BACK]);

    // Once more: this time, Ollama fails.
    for (error, words) in [
        ("write: no space left on device", "plus assez de place"),
        (
            "dial tcp: lookup registry.ollama.ai: no such host",
            "problème de connexion",
        ),
    ] {
        server.download(Download::Fails(error));
        menu.press("\u{1b}[B\r");
        menu.choose(&["Télécharger gemma4:e4b", "Non"], 1);
        menu.read(&[words, "Quel modèle ?", BACK]);
    }
    assert_eq!(settings(&world), before);
    assert_eq!(server.downloads().len(), 4);

    // Then the one that is there.
    menu.press("\r");
    menu.read(&["Réglages enregistrés", "→ Chercher"]);
    let saved: Value = serde_json::from_str(&settings(&world)).unwrap();
    assert_eq!(saved["provider_model"], "other:1");
}

#[test]
fn a_model_downloaded_on_the_way_is_used_at_once() {
    let world = World::new();
    let server = MockServer::start();
    let mut menu = with_another_model(&world, &server);
    menu.choose(
        &["est téléchargé", "→ Traduire les noms", HOW_MANY, BACK],
        0,
    );
    menu.read(&["Terminé", ACTIONS]);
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
    let shown = menu.choose(
        &[
            "Or perdu.",
            "Il manque le code du jeu \\V[1]",
            "Corriger ces lignes",
            "Non",
        ],
        1,
    );
    assert!(!shown.contains("missing_placeholder"), "{shown}");
    menu.read(&[
        "Arrêté avant l'export",
        "1 ligne avec une erreur critique",
        "Corriger les lignes bloquées",
        ACTIONS,
    ]);
    assert!(!world.path().join("mz/hoshi2star.zip").exists());
    assert_eq!(server.calls().len(), calls);
}

/// "Tout faire", down to the line that lost its game code.
fn blocked_menu() -> (World, MockServer, Terminal) {
    let (world, server, id) = ready();
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE segments SET target_text = 'Or perdu.' \
         WHERE source_text LIKE '%\\V[1]%'",
    );
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.choose(&["Corriger ces lignes maintenant ?", "Non"], 0);
    (world, server, menu)
}

const LINE: &str = "Que faire de cette ligne ?";
const LINE_END: &str = "Arrêter les corrections";
const TYPED: &str = "Traduction (vide : passer)";
/// Erases what is already in a question.
const ERASE: &str = "\u{7f}";

#[test]
fn a_blocked_line_is_corrected_then_the_game_exported() {
    let (world, server, mut menu) = blocked_menu();
    let zip = world.path().join("mz/hoshi2star.zip");
    let calls = server.calls().len();

    // The current text is there, to be edited: still wrong at first.
    menu.choose(
        &["Ligne 1 sur 1", "Texte du jeu", "Or perdu.", LINE, LINE_END],
        0,
    );
    menu.answer(&[TYPED, "Or perdu."], &format!("{ERASE} !"));
    menu.choose(
        &[
            "bloque encore",
            "Or perdu !",
            "Il manque le code",
            LINE,
            LINE_END,
        ],
        0,
    );
    assert!(!zip.exists());
    menu.answer(&[TYPED, "Or perdu !"], " \\V[1] pièces");
    menu.read(&["ne bloque plus", "→ Contrôler", "Terminé", ACTIONS]);

    assert!(zip.is_file());
    let saved = world.query("SELECT target_text FROM segments WHERE source_text LIKE '%\\V[1]%'");
    assert_eq!(saved, ["Or perdu ! \\V[1] pièces"]);
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_blocked_line_can_be_left_as_it_is() {
    let (world, _server, mut menu) = blocked_menu();
    // Emptied, then skipped with Esc, then from its own entry.
    menu.choose(&[LINE, LINE_END], 0);
    menu.answer(&[TYPED, "Or perdu."], &ERASE.repeat(9));
    menu.read(&[
        "laissée telle quelle",
        "Bloque encore",
        "Arrêté avant",
        ACTIONS,
    ]);
    menu.press(&format!("{}\r", "\u{1b}[B".repeat(9)));
    menu.read(&[LINE, LINE_END]);
    menu.press("\u{1b}");
    menu.read(&["Bloque encore l'export : 1 ligne", ACTIONS]);
    let saved = world.query("SELECT target_text FROM segments WHERE source_text LIKE '%\\V[1]%'");
    assert_eq!(saved, ["Or perdu."]);
}

#[test]
fn quit_ends_the_program_from_a_game() {
    let (world, _server, _id) = ready();
    let mut menu = project_menu(&world);
    let shown = menu.choose(&["Échap : retour", ACTIONS, "Quitter"], 12);
    assert!(shown.contains("Ctrl+C : quitter"), "{shown}");
    assert_eq!(menu.ended(), Some(0));

    // The code of the last command: the export is refused.
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 10);
    menu.choose(&["Export refusé", ACTIONS], 12);
    assert_eq!(menu.ended(), Some(4));
}

#[test]
fn the_menu_names_its_entries_and_not_the_commands() {
    let (world, server, id) = ready();
    // Refused by the engine: one name fails.
    server.answer("案内人", "案内人");
    let mut menu = project_menu(&world);
    let mut shown = menu.read(&[ACTIONS]);
    // Translates before anything is prepared, then each entry in turn.
    for down in [6, 1, 2, 3, 4, 5, 7, 8, 10] {
        menu.press(&format!("{}\r", "\u{1b}[B".repeat(down)));
        if down == 6 {
            menu.answer(&[NUMBER], "2");
        }
        shown += &menu.read(&[ACTIONS]);
        if down == 7 {
            world.execute("UPDATE segments SET target_text = '' , status = 'untranslated'");
        }
    }
    assert!(shown.contains("Relire les noms »"), "{shown}");
    assert!(shown.contains("choisis « Chercher les noms »"), "{shown}");
    for command in [
        "hoshi2star-cli",
        "glossary",
        "translate",
        "segments",
        "--",
        &id[..8],
    ] {
        // The id is a field of "status".
        let expected = usize::from(command == &id[..8]);
        assert_eq!(
            shown.matches(command).count(),
            expected,
            "{command}: {shown}"
        );
    }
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
    menu.read(&[HOW_MANY, BACK]);
}

#[test]
fn a_server_and_its_model_are_chosen_in_the_settings() {
    let world = World::new();
    let server = MockServer::start();
    world.data(&["config", "set", "theme", "light"]);
    world.use_ollama(SILENT, BEST);
    let before = settings(&world);
    let mut menu = Terminal::menu(&world);

    // The first steps can be skipped.
    menu.choose(&["Que faire ?", "Passer cette étape"], 2);

    // A silent server changes nothing.
    menu.choose(&["plus tard", PROJECTS], 1);
    menu.choose(&["Que changer ?", "Ne rien changer"], 0);
    menu.choose(&["Quel serveur ?", "Ne rien changer"], 0);
    menu.choose(&["Quelle adresse ?", "une autre adresse"], 1);
    menu.answer(&["Adresse du serveur"], "http://127.0.0.1:9/v1");
    menu.choose(&["pas trouvé", "Que faire ?", BACK], 2);
    menu.read(&["n'ont pas changé", PROJECTS]);
    assert_eq!(settings(&world), before);

    // Another server: its address, then one of its models. A key is refused.
    menu.press("\u{1b}[B\r");
    menu.choose(&["Que changer ?", "Ne rien changer"], 0);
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
    let server = MockServer::start();
    world.use_server(&server);
    let mut menu = Terminal::menu(&world);
    let mut open = |down| {
        menu.choose(&[PROJECTS], 0);
        other_folder(&mut menu);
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
    other_folder(&mut menu);
    menu.answer(&["Dossier du jeu"], game.to_str().unwrap());
    menu.choose(&["Langue du jeu", "zh"], 0);
    menu.choose(&["Traduire en", "zh"], 0);
    menu.choose(&["d'autres langues", "ja → en", "Rouvrir", "Non"], 0);
    menu.read(&["rouvert", LINES, ACTIONS]);
}

#[test]
fn a_game_is_chosen_in_the_games_folder() {
    let world = World::new();
    let server = MockServer::start();
    world.use_server(&server);
    let usual = world.path().join("Hoshi2Star/Jeux");
    let mut menu = Terminal::menu(&world);

    // Proposed with its path, created, and still empty.
    menu.choose(&[PROJECTS], 0);
    menu.choose(
        &[
            "une copie",
            usual.to_str().unwrap(),
            "Créer ce dossier",
            BACK,
        ],
        0,
    );
    menu.read(&[
        "Dossier créé",
        "Aucun jeu à traduire ici",
        "Réessayer",
        BACK,
    ]);
    assert!(usual.is_dir());

    world.game_named("mz", "Hoshi2Star/Jeux/Un jeu");
    world.game_named("mv", "Hoshi2Star/Jeux/Archive/Dedans");
    packed_game(&world, "こんにちは");
    std::fs::rename(world.path().join("wolf"), usual.join("Loup")).unwrap();
    std::fs::create_dir(usual.join("Photos")).unwrap();
    menu.press("\r");
    let list = menu.choose(&["Quel jeu ?", "Autre dossier…", BACK], 2);
    for line in [
        "1 (Photos)",
        "Archive/Dedans · RPG Maker MV/MZ",
        "Loup · Wolf RPG · à déchiffrer",
        "Un jeu · RPG Maker MV/MZ",
    ] {
        assert!(list.contains(line), "{line}: {list}");
    }
    assert!(!list.contains("déjà"), "{list}");
    menu.choose(&["Langue du jeu", "zh"], 0);
    menu.choose(&["Traduire en", "zh"], 0);
    menu.choose(&["Projet créé", ACTIONS], 11);

    // Known now: straight to what can be done with it.
    menu.choose(&[PROJECTS], 1);
    let list = menu.choose(&["Quel jeu ?", "Autre dossier…", BACK], 2);
    assert_eq!(list.matches("déjà dans les projets").count(), 1, "{list}");
    assert!(list.contains("Un jeu · RPG Maker MV/MZ · déjà"), "{list}");
    let shown = menu.choose(&[ACTIONS, "Quitter"], 12);
    assert!(!shown.contains("Langue du jeu"), "{shown}");
    assert_eq!(menu.ended(), Some(0));
    assert_eq!(
        world.data(&["list"])["projects"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn another_games_folder_is_chosen_in_the_settings() {
    let (world, _server, _id) = ready();
    let before: Value = serde_json::from_str(&settings(&world)).unwrap();
    assert!(before.get("games_dir").is_none());
    std::fs::write(world.path().join("fichier"), "").unwrap();
    world.game_named("mv", "Mes jeux/Deux");
    let folder = world.path().join("Mes jeux");
    let mut menu = Terminal::menu(&world);

    menu.choose(&[PROJECTS], 2);
    menu.choose(&["Que changer ?", "Ne rien changer"], 1);
    menu.answer(
        &["Hoshi2Star/Jeux", "Nouveau dossier des jeux"],
        "~/fichier",
    );
    menu.answer(
        &["Ce n'est pas un dossier", "Nouveau dossier des jeux"],
        "~/Mes jeux",
    );
    menu.choose(&["n'ont pas été déplacés", PROJECTS], 1);
    menu.read(&["Deux · RPG Maker MV/MZ", "Autre dossier…", BACK]);

    let mut after: Value = serde_json::from_str(&settings(&world)).unwrap();
    assert_eq!(after["games_dir"], folder.to_str().unwrap());
    after.as_object_mut().unwrap().remove("games_dir");
    assert_eq!(after, before);
    assert!(folder.join("Deux/www/data").is_dir());
}
