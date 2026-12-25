//! Plan CM: a whole game from the menu, without typing a command.

use std::time::Duration;

use hoshi2star_lib::core::project_lock::ProjectLock;
use serde_json::Value;

use crate::server::{Download, MockServer, MODEL};
use crate::terminal::{plain, wait_until, Terminal};
use crate::wolf::packed_game;
use crate::world::{block_on, World};

const PROJECTS: &str = "Réglages (serveur";
const ACTIONS: &str = "Changer de projet";
/// The last line of the lists behind an entry.
const HERE: &str = "Corriger sans navigateur…";
const MORE: &str = "Plus d'options…";
/// The question at the end of an export.
const END: &str = "Retour au menu";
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
pub fn ready() -> (World, MockServer, String) {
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
pub fn project_menu(world: &World) -> Terminal {
    let mut menu = Terminal::menu(world);
    menu.choose(&[PROJECTS], 0);
    menu
}

/// From the actions of a game to what corrects it in the terminal.
pub fn without_browser(menu: &mut Terminal) -> String {
    menu.pick(&[ACTIONS, "Quitter"], MORE) + &menu.pick(&[HERE, BACK], HERE)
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
    let end = menu.read(&[
        "Le jeu est traduit",
        "34 sur 34",
        zip.to_str().unwrap(),
        END,
    ]);
    assert!(!end.contains(CHOOSE), "{end}");

    assert!(zip.is_file());
    let project = world.data(&["list"])["projects"][0].clone();
    assert_eq!(project["sourceLang"], "ja");
    assert_eq!(project["targetLang"], "es");
    assert_eq!(project["stats"]["untranslatedCount"], 0);

    // Once more: a new zip, without a request.
    let calls = server.calls().len();
    std::fs::remove_file(&zip).unwrap();
    menu.press("\u{1b}[B\r");
    menu.choose(&[ACTIONS], 0);
    let again = menu.read(&["Le zip est prêt", END]);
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
    // The names among them come from the glossary.
    assert_eq!(lines_sent(&server), 1);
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
    let second = menu.choose(&[BATCH, HOW_MANY, STOP], 3);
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
    let end = menu.read(&["Le jeu est traduit", END]);
    assert!(!end.contains(BATCH), "{end}");
    assert!(lines_sent(&server) - sent <= rest as usize);
    assert_eq!(left(&world), 0);
}

#[test]
fn a_number_of_lines_without_the_other_steps() {
    let (world, server, id) = ready();
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], MORE);
    menu.pick(&[BACK], "Traduire un nombre");
    menu.answer(&[NUMBER], "2");
    let shown = menu.read(&["2 traduites", BACK]);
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
    menu.read(&["Le jeu est traduit", END]);
    let sent = lines_sent(&server) - sent;
    assert!((1..=left as usize).contains(&sent), "{sent} of {left}");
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
    menu.read(&["Le jeu est traduit", END]);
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
    menu.read(&["Le jeu est traduit", END]);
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
    let shown = menu.pick(
        &[
            "Or perdu.",
            "Il manque le code du jeu \\V[1]",
            "Corriger ces lignes",
            "Non",
        ],
        "Non",
    );
    assert!(!shown.contains("missing_placeholder"), "{shown}");
    menu.read(&[
        "Arrêté avant l'export",
        "1 ligne avec une erreur critique",
        "Relire et corriger dans le navigateur",
        "34 sur 34 · 1 à corriger",
        "navigateur (1 à corriger)",
        ACTIONS,
    ]);
    assert!(!world.path().join("mz/hoshi2star.zip").exists());
    assert_eq!(server.calls().len(), calls);
}

/// "Tout faire", down to the line that lost its game code.
pub fn blocked_menu() -> (World, MockServer, Terminal) {
    let (world, server, id) = ready();
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE segments SET target_text = 'Or perdu.' \
         WHERE source_text LIKE '%\\V[1]%'",
    );
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.choose(&["Corriger ces lignes maintenant ?", "Non"], 1);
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
    menu.read(&["ne bloque plus", "→ Contrôler", "Le jeu est traduit", END]);

    assert!(zip.is_file());
    let saved = world.query("SELECT target_text FROM segments WHERE source_text LIKE '%\\V[1]%'");
    assert_eq!(saved, ["Or perdu ! \\V[1] pièces"]);
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_line_typed_during_an_export_is_kept_until_its_end() {
    let (world, _server, mut menu) = blocked_menu();
    let id = world.query("SELECT id FROM projects").remove(0);
    // As an export of the app, or of another terminal, holds it.
    let export = block_on(ProjectLock::for_export(&world.data_dir(), &id)).unwrap();
    menu.choose(&[LINE, LINE_END], 0);
    menu.answer(&[TYPED, "Or perdu."], " \\V[1] pièces");
    let kept = "Que faire de ton texte ?";
    menu.choose(&["Un export de ce jeu est en cours", kept, "Laisser"], 0);
    menu.read(&["Un export de ce jeu est en cours", kept, "Laisser"]);
    let saved = "SELECT target_text FROM segments WHERE source_text LIKE '%\\V[1]%'";
    assert_eq!(world.query(saved), ["Or perdu."]);
    drop(export);
    menu.press("\r");
    menu.read(&["ne bloque plus", "Le jeu est traduit", END]);
    assert_eq!(world.query(saved), ["Or perdu. \\V[1] pièces"]);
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
    menu.press("\r");
    menu.pick(&["Corriger ces lignes maintenant ?"], "Non");
    without_browser(&mut menu);
    menu.pick(&[BACK], "Corriger les lignes bloquées");
    menu.read(&[LINE, LINE_END]);
    menu.press("\u{1b}");
    menu.pick(&["Bloque encore l'export : 1 ligne", BACK], BACK);
    menu.pick(&[HERE, BACK], BACK);
    menu.read(&["navigateur (1 à corriger)", ACTIONS]);
    let saved = world.query("SELECT target_text FROM segments WHERE source_text LIKE '%\\V[1]%'");
    assert_eq!(saved, ["Or perdu."]);
}

#[test]
fn quit_ends_the_program_from_a_game() {
    let (world, _server, _id) = ready();
    let mut menu = project_menu(&world);
    let shown = menu.pick(&["Échap : retour", ACTIONS], "Quitter");
    assert!(shown.contains("Ctrl+C : quitter"), "{shown}");
    assert_eq!(menu.ended(), Some(0));

    // The code of the last command: the export is refused.
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], "Exporter");
    menu.pick(&["Export refusé", ACTIONS], "Quitter");
    assert_eq!(menu.ended(), Some(4));
}

/// Every entry of each level, in turn. A message in « … » that starts with a
/// capital letter names an entry.
#[test]
fn the_menu_names_its_entries_and_not_the_commands() {
    let (world, server, id) = ready();
    // Refused by the engine: one name fails.
    server.answer("案内人", "案内人");
    let mut menu = project_menu(&world);
    let mut shown = String::new();
    // Translates before anything is prepared.
    shown += &menu.pick(&[ACTIONS], MORE);
    shown += &menu.pick(&[BACK], "Traduire un nombre");
    menu.answer(&[NUMBER], "2");
    for entry in [
        "Voir les options",
        "Chercher les noms",
        "Traduire les noms",
        "Traduire tout ce qui reste",
        "Retirer ce projet",
    ] {
        shown += &menu.pick(&[BACK], entry);
    }
    menu.choose(&["Retirer", "Non"], 0);
    shown += &menu.pick(&["Projet gardé", BACK], BACK);
    shown += &menu.pick(&[ACTIONS], "Relire et corriger");
    shown += &menu.pick(&["Impossible d'ouvrir", ACTIONS], MORE);
    shown += &menu.pick(&[HERE, BACK], HERE);
    shown += &menu.pick(&[BACK], "Contrôler");
    world.execute("UPDATE segments SET target_text = '', status = 'untranslated'");
    shown += &menu.pick(&[BACK], "Contrôler");
    shown += &menu.pick(&[BACK], "Voir les lignes signalées");
    shown += &menu.pick(&[BACK], "Relire les noms");
    shown += &menu.pick(&["Choisis un nom", BACK], BACK);
    shown += &menu.pick(&[BACK], "Corriger les lignes bloquées");
    menu.pick(&[LINE, LINE_END], LINE_END);
    shown += &menu.pick(&["Bloque encore", BACK], BACK);
    shown += &menu.pick(&[HERE, BACK], BACK);
    shown += &menu.pick(&[ACTIONS], "Exporter");
    shown += &menu.read(&["Export refusé", ACTIONS]);

    let shown = plain(&shown);
    let mut named = 0;
    for part in shown.split("« ").skip(1) {
        let name = part.split(" »").next().unwrap();
        if name.starts_with(char::is_uppercase) {
            named += 1;
            assert!(
                [
                    "Tout faire",
                    "Relire et corriger dans le navigateur",
                    HERE,
                    MORE,
                    "Chercher les noms",
                    "Relire les noms",
                    "Corriger les lignes bloquées",
                    "Voir les lignes signalées",
                ]
                .contains(&name),
                "{name}: {shown}"
            );
        }
    }
    assert!(named >= 6, "{named}: {shown}");
    for command in [
        "hoshi2star-cli",
        "glossary",
        "translate",
        "segments",
        "--",
        &id[..8],
    ] {
        assert!(!shown.contains(command), "{command}: {shown}");
    }
}

/// A file manager that notes what it is asked for, and talks too much.
pub fn file_manager(world: &World, code: u8) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = world.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let asked = world.path().join("asked");
    let program = bin.join("xdg-open");
    let script = format!(
        "#!/bin/sh\necho BRUIT\necho BRUIT >&2\nprintf '%s|%s' \"$#\" \"$1\" > '{}'\nexit {code}\n",
        asked.display()
    );
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    asked
}

/// A translated game in a folder that a shell would misread.
pub fn translated() -> (World, MockServer, String, std::path::PathBuf) {
    let world = World::new();
    let server = MockServer::start();
    world.use_server(&server);
    let game = world.game_named("mz", "Mon $(jeu) 'à moi'");
    let id = world.open(&game);
    world.data(&["glossary", "scan", &id]);
    world.data(&["glossary", "translate", &id]);
    world.data(&["translate", &id]);
    (world, server, id, game)
}

#[test]
fn the_end_of_an_export_is_seen_and_leads_somewhere() {
    let (world, _server, _id, game) = translated();
    let asked = file_manager(&world, 0);
    let zip = game.join("hoshi2star.zip");
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], "Exporter");
    let end = [
        "Le jeu est traduit",
        "34 sur 34",
        zip.to_str().unwrap(),
        "Le zip est prêt",
        "extrais ce zip",
        "Ouvrir le dossier du zip",
        END,
    ];
    let shown = menu.choose(&end, 0);
    let (_, after) = shown.split_once("Le jeu est traduit").unwrap();
    assert!(!after.contains(ACTIONS), "{shown}");

    // Then the same question, on "back to the menu".
    let shown = menu.choose(&["Dossier ouvert", END, "Quitter"], 0);
    assert!(!shown.contains("BRUIT"), "{shown}");
    let expected = format!("1|{}", game.display());
    assert_eq!(std::fs::read_to_string(&asked).unwrap(), expected);

    // It cannot open: its path is given.
    file_manager(&world, 3);
    menu.pick(&[ACTIONS], "Exporter");
    menu.choose(&[END], 0);
    let folder = game.to_str().unwrap();
    menu.pick(&["Impossible d'ouvrir", folder, END], "Quitter");
    assert_eq!(menu.ended(), Some(0));
}

#[test]
fn a_zip_without_anything_new_is_said_so() {
    let (world, server, id, game) = translated();
    let calls = server.calls().len();
    let mut menu = project_menu(&world);
    let mut again = |change: &dyn Fn(), expected: &str| {
        change();
        menu.pick(&[ACTIONS], "Tout faire");
        let shown = menu.pick(&[expected, END], END);
        let same = shown.contains("Rien de nouveau");
        assert_eq!(same, expected.starts_with("Rien"), "{shown}");
        assert!(game.join("hoshi2star.zip").is_file());
    };
    let (same, new) = ("Rien de nouveau", "Le zip est prêt");
    again(&|| {}, new);
    again(&|| {}, same);
    let line = world.data(&["segments", &id, "--search", "\\V[1]"])["segments"][0].clone();
    let edit = serde_json::json!([{
        "id": line["id"],
        "target": format!("{} Oui.", line["target"].as_str().unwrap()),
    }]);
    again(
        &|| {
            let run = world.run_with_input(&["--json", "set", &id], &edit.to_string());
            assert_eq!(run.code, 0);
        },
        new,
    );
    again(&|| {}, same);
    // The zip itself.
    again(
        &|| std::fs::remove_file(game.join("hoshi2star.zip")).unwrap(),
        new,
    );
    again(
        &|| std::fs::write(game.join("hoshi2star.zip"), "abîmé").unwrap(),
        new,
    );
    assert_eq!(server.calls().len(), calls);
}

#[test]
fn a_project_is_removed_only_after_a_yes() {
    let (world, _server, id, game) = translated();
    world.data(&["export", &id]);
    let line = world.data(&["segments", &id])["segments"][0].clone();
    let edit = serde_json::json!([{ "id": line["id"], "target": line["target"] }]);
    world.run_with_input(&["--json", "set", &id], &edit.to_string());
    let memory = world.query("SELECT source_text FROM tm_entries");
    assert_eq!(memory.len(), 1);
    world.data(&["glossary", "add", &id, "共有", "Partagé", "--global"]);
    let translations = |world: &World| {
        world.query("SELECT COALESCE(project_id, 'tous') FROM terminology_translations")
    };
    assert!(translations(&world).contains(&id));

    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], MORE);
    menu.pick(&[BACK], "Retirer ce projet");
    menu.choose(
        &["Perdu pour de bon", "34 lignes", "Gardé", "Retirer", "Non"],
        0,
    );
    menu.pick(&["Projet gardé", BACK], "Retirer ce projet");
    assert_eq!(world.query("SELECT id FROM projects"), [id.as_str()]);

    // An operation is running on it.
    let lock = hold_project(&world, &id);
    menu.choose(&["Retirer", "Non"], 1);
    menu.read(&["Une autre opération est en cours", BACK]);
    assert_eq!(world.query("SELECT id FROM projects"), [id.as_str()]);
    drop(lock);

    menu.press("\u{1b}[A\u{1b}[A\r");
    menu.choose(&["Retirer", "Non"], 1);
    let shown = menu.read(&["Projet retiré", PROJECTS]);
    assert!(!shown.contains(ACTIONS), "{shown}");
    for table in ["projects", "source_files", "segments"] {
        let left = world.query(&format!("SELECT CAST(COUNT(*) AS TEXT) FROM {table}"));
        assert_eq!(left, ["0"], "{table}");
    }
    assert_eq!(translations(&world), ["tous"]);
    assert_eq!(world.query("SELECT source_text FROM tm_entries"), memory);
    assert!(game.join("hoshi2star.zip").is_file());
    assert!(game.join("data/Map001.json").is_file());
    assert!(!game.join(".hoshi2star.json").exists());
}

/// As a translation holds it.
pub fn hold_project(world: &World, id: &str) -> std::fs::File {
    let path = world.data_dir().join(format!("locks/{id}.lock"));
    let file = std::fs::File::open(path).unwrap();
    file.lock().unwrap();
    file
}

#[test]
fn a_missing_game_folder_is_said_and_removes_nothing() {
    let (world, _server, id) = ready();
    let (game, away) = (world.path().join("mz"), world.path().join("ailleurs"));
    std::fs::rename(&game, &away).unwrap();

    // The commands: same codes as before.
    let status = world.data(&["status", &id]);
    assert_eq!(status["folderMissing"], true);
    assert_eq!(world.data(&["list"])["projects"][0]["folderMissing"], true);
    let run = world.run(&["status", &id]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("introuvable"), "{run:#?}");
    assert!(!run.stdout.contains("hoshi2star-cli"), "{}", run.stdout);
    assert!(world.run(&["list"]).stdout.contains("dossier introuvable"));

    let mut menu = Terminal::menu(&world);
    menu.choose(&["dossier introuvable", PROJECTS], 0);
    let missing = ["Dossier du jeu introuvable", "Réessayer", BACK];
    let shown = menu.choose(&missing, 0);
    assert!(!shown.contains("Tout faire"), "{shown}");
    menu.pick(&missing, "Retirer ce projet");
    menu.choose(&["Retirer", "Non"], 0);
    menu.pick(&missing, BACK);
    menu.choose(&["dossier introuvable", PROJECTS], 0);
    menu.read(&missing);
    std::fs::rename(&away, &game).unwrap();
    menu.press("\r");
    menu.read(&["Tout faire", ACTIONS]);
    assert_eq!(world.data(&["status", &id])["folderMissing"], false);
}

/// Two names in one line, translated otherwise: two errors, one line.
#[test]
fn lines_pointed_out_are_shown_kept_or_corrected() {
    let (world, _server, id, _game) = translated();
    let line = world.data(&["segments", &id, "--search", "\\V[1]"])["segments"][0].clone();
    let source = line["source"].as_str().unwrap();
    let words: Vec<char> = source
        .chars()
        .filter(|character| ('\u{4e00}'..='\u{9fff}').contains(character))
        .collect();
    for (word, target) in [(words[0], "Premier"), (words[1], "Second")] {
        world.data(&["glossary", "add", &id, &word.to_string(), target]);
    }
    let report = world.data(&["qa", &id]);
    let errors = report["report"]["errorsByType"]["terminology_mismatch"].as_u64();
    let lines = report["linesByType"]["terminology_mismatch"].as_u64();
    assert!(errors > lines && lines > Some(0), "{report}");
    let table = world.run(&["qa", &id]).stdout;
    let row = table
        .lines()
        .find(|row| row.contains("terminology_mismatch"))
        .unwrap();
    assert!(
        row.trim_end().ends_with(&lines.unwrap().to_string()),
        "{row}"
    );

    let mut menu = project_menu(&world);
    without_browser(&mut menu);
    menu.pick(&[BACK], "Contrôler");
    menu.pick(&["Seulement signalé", BACK], "Voir les lignes signalées");
    let start: String = source.chars().take(4).collect();
    let choice = format!("Corriger {start}");
    let shown = menu.read(&["devrait être traduit par", "Garder ces lignes", BACK_PAGE]);
    assert!(
        shown.contains("« Premier »") && shown.contains("« Second »"),
        "{shown}"
    );
    // Kept: nothing changes, and the export is still possible.
    menu.press("\r");
    let kept = world.data(&["segments", &id, "--search", "\\V[1]"])["segments"][0].clone();
    assert_eq!(kept["target"], line["target"]);
    menu.pick(&[BACK], "Voir les lignes signalées");
    menu.pick(&["Garder ces lignes"], &choice);
    let gold = world.data(&["glossary", "list", &id, "--search", "ゴールド"]);
    let gold = gold["terms"][0]["target"].as_str().unwrap();
    menu.answer(&[TYPED], &format!(" Premier Second {gold}"));
    menu.read(&["n'est plus signalée"]);
    let fixed = world.data(&["segments", &id, "--search", "\\V[1]"])["segments"][0].clone();
    let expected = format!("{} Premier Second {gold}", line["target"].as_str().unwrap());
    assert_eq!(fixed["target"], expected);
}

/// Of the list of the lines pointed out.
const BACK_PAGE: &str = "retour";

#[test]
fn a_name_is_corrected_without_rewriting_the_lines() {
    let (world, server, id, _game) = translated();
    let calls = server.calls().len();
    let texts = |world: &World| world.query("SELECT target_text FROM segments ORDER BY id");
    let before = texts(&world);
    let mut menu = project_menu(&world);
    without_browser(&mut menu);
    menu.pick(&[BACK], "Relire les noms");
    menu.pick(&["Choisis un nom", BACK], "案内人");
    menu.choose(&["Corriger la traduction", "Retirer ce nom", BACK], 0);
    menu.answer(&["Traduction de 案内人"], " juste");
    // No by default.
    menu.choose(&["Déjà traduites sans", "Les retraduire", "Non"], 0);
    let shown = menu.pick(
        &[
            "Laissées telles quelles",
            "Voir les lignes signalées",
            "Choisis un nom",
            "juste",
        ],
        BACK,
    );
    assert!(!shown.contains("l'app"), "{shown}");
    let terms = world.data(&["glossary", "list", &id, "--search", "案内人"]);
    let target = terms["terms"][0]["target"].as_str().unwrap();
    assert!(target.ends_with(" juste"), "{target}");
    assert_eq!(texts(&world), before);
    assert_eq!(server.calls().len(), calls);
    // The lines without the new name are now pointed out.
    menu.pick(&[BACK], "Voir les lignes signalées");
    menu.read(&["案内人", " juste", "Garder ces lignes"]);
}

/// Lynn / Rin the Wizard, as a real model answered.
#[test]
fn names_that_contradict_are_settled_before_the_lines() {
    let (world, server, id) = ready();
    server.answer("リン", "Lynn");
    server.answer("魔法使いリン", "Rin the Wizard");
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    let pair = "リン → Lynn / 魔法使いリン → Rin the Wizard";
    let question = "Le même nom aurait deux traductions";
    let choices = [
        pair,
        question,
        "Relire dans le navigateur",
        "Corriger リン → Lynn",
        "Corriger 魔法使いリン",
        "Continuer ainsi",
        BACK,
    ];
    // Back: nothing is translated, nothing is changed.
    menu.pick(&choices, BACK);
    menu.pick(&["Arrêté ici", ACTIONS], MORE);
    assert_eq!(lines_sent(&server), 0);

    // It comes back, also without the sequence.
    menu.pick(&[BACK], "Traduire tout ce qui reste");
    menu.choose(&choices, 1);
    menu.answer(&["Traduction de リン"], "\u{8}\u{8}\u{8}\u{8}Rin");
    menu.read(&["Rin", "34 traduites", BACK]);
    let line = &world.data(&["segments", &id, "--search", "魔法使いリン"])["segments"][0];
    assert_eq!(line["target"], "Rin the Wizard");
}

#[test]
fn contradicting_names_may_be_kept() {
    let (world, server, _) = ready();
    server.answer("リン", "Lynn");
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.pick(
        &["se contredisent", "Continuer ainsi", BACK],
        "Continuer ainsi",
    );
    menu.read(&[HOW_MANY, BACK]);
}

/// Read, add, translate again, remove.
#[test]
fn a_name_is_added_applied_and_removed() {
    let (world, server, id, _game) = translated();
    let mut menu = project_menu(&world);
    without_browser(&mut menu);
    menu.pick(&[BACK], "Relire les noms");
    let list = menu.pick(&["Choisis un nom", BACK], "Ajouter un nom");
    let list = plain(&list);
    assert!(list.contains("リン → Rin · 1 ligne"), "{list}");
    assert!(
        list.contains("└ 魔法使いリン → Rin le mage · 1 ligne"),
        "{list}"
    );
    assert!(!list.contains("防御力"), "{list}");

    // A text of a line that holds more than it.
    let defence = "防御力";
    menu.answer(&["Nom, écrit comme dans le jeu"], defence);
    menu.answer(&["Traduction de 防御力"], "Défense");
    let calls = server.calls().len();
    menu.choose(&["Défense", "Les retraduire maintenant", "Non"], 1);
    let shown = plain(&menu.pick(&["retraduite", "Choisis un nom", BACK], defence));
    assert!(shown.contains("防御力 → Défense"), "{shown}");
    // The line that is the name itself is copied.
    assert_eq!(server.calls().len(), calls);
    let line = world.data(&["segments", &id, "--search", defence])["segments"][0].clone();
    assert_eq!(line["target"], "Défense");

    menu.choose(&["Corriger la traduction", "Retirer ce nom", BACK], 1);
    menu.choose(&["dans aucun de tes jeux", "Retirer 防御力", "Non"], 0);
    menu.pick(&["Choisis un nom", BACK], defence);
    menu.choose(&["Retirer ce nom", BACK], 1);
    menu.choose(&["Retirer 防御力", "Non"], 1);
    let list = plain(&menu.read(&["Choisis un nom", BACK]));
    assert!(!list.contains("防御力 → Défense ·"), "{list}");
    let line = world.data(&["segments", &id, "--search", defence])["segments"][0].clone();
    assert_eq!(line["target"], "Défense");
}

#[test]
fn a_name_in_failure_stops_before_the_lines() {
    let (world, server, id) = ready();
    // Copied from the source: refused by the engine.
    server.answer("案内人", "案内人");
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.read(&["1 nom sans traduction", "écran Noms", ACTIONS]);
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
    menu.pick(&["Projet créé", ACTIONS], ACTIONS);

    // Known now: straight to what can be done with it.
    menu.choose(&[PROJECTS], 1);
    let list = menu.choose(&["Quel jeu ?", "Autre dossier…", BACK], 2);
    assert_eq!(list.matches("déjà dans les projets").count(), 1, "{list}");
    assert!(list.contains("Un jeu · RPG Maker MV/MZ · déjà"), "{list}");
    let shown = menu.pick(&[ACTIONS], "Quitter");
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

#[test]
fn the_rests_are_chosen_in_the_settings() {
    let (world, _server, _id) = ready();
    let rests = || {
        let kept: Value = serde_json::from_str(&settings(&world)).unwrap();
        [kept["rest_every_mins"].clone(), kept["rest_mins"].clone()]
    };
    // Set elsewhere: shown as it is, and kept as long as nothing is chosen.
    world.data(&["config", "set", "rest_every_mins", "45", "rest_mins", "7"]);
    let before = settings(&world);
    let mut menu = Terminal::menu(&world);
    let current = |menu: &mut Terminal, now: &str| {
        menu.pick(&["Que changer ?", "Ne rien changer"], "Les pauses");
        menu.read(&[now, "Quelles pauses ?", "Ne rien changer"]);
    };
    let list = ["Quel projet ?", "Quitter"];
    menu.pick(&list, "Réglages");
    current(&mut menu, "Réglage actuel : 7 min toutes les 45 min.");
    menu.press("\r");
    menu.pick(&list, "Réglages");
    current(&mut menu, "Réglage actuel : 7 min toutes les 45 min.");
    menu.press("\u{1b}");
    menu.pick(&list, "Réglages");
    assert_eq!(settings(&world), before);

    // Read again by the commands and the app, under the same keys.
    let mut change = |now: &str, choice: &str, kept: [u64; 2]| {
        menu.pick(&["Que changer ?", "Ne rien changer"], "Les pauses");
        menu.pick(&[now, "Quelles pauses ?", "Ne rien changer"], choice);
        menu.pick(&["Réglages enregistrés", list[0], list[1]], "Réglages");
        assert_eq!(rests(), kept.map(Value::from));
    };
    change("7 min toutes les 45 min", "Doux", [10, 5]);
    change("actuel : Doux", "Sans pause", [20, 0]);
    change("actuel : Sans pause", "Normal", [20, 3]);
}
