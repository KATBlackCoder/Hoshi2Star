//! The page of the browser, from the terminal: where it opens, how the menu
//! waits for it, and `web`. The page itself is played by requests.

use std::process::Stdio;

use serde_json::{json, Value};

use crate::menu::{
    blocked_menu, file_manager, hold_project, project_menu, ready, translated, without_browser,
};
use crate::terminal::{ended, plain, wait_until, Terminal};
use crate::world::{block_on, finish, World};

const PROJECTS: &str = "Réglages (serveur";
const ACTIONS: &str = "Changer de projet";
const OPEN: &str = "Ouvrir dans le navigateur";
const REVIEW: &str = "Relire et corriger dans le navigateur";
const WAIT: &str = "Corrige dans la page, puis appuie sur Entrée pour continuer";
const STOP: &str = "S'arrêter là";
const FIXED: &str = "Or \\V[1] pièces";

/// The page, as a browser holds it.
struct Page {
    base: String,
    session: Value,
}

impl Page {
    fn enter(address: &str) -> Self {
        let (base, ticket) = address.split_once("/#").unwrap();
        let base = base.to_string();
        let reply = send(
            "POST",
            &format!("{base}/api/session"),
            "",
            json!({ "ticket": ticket }),
        );
        let (status, session) = reply.expect("the server answers");
        assert_eq!(status, 200, "{session}");
        Self { base, session }
    }

    fn try_call(&self, method: &str, path: &str, body: Value) -> Option<(u16, Value)> {
        let key = self.session["key"].as_str().unwrap();
        send(method, &format!("{}/api{path}", self.base), key, body)
    }

    fn call(&self, method: &str, path: &str, body: Value) -> Value {
        let (status, answer) = self.try_call(method, path, body).unwrap();
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    }

    /// Give another translation to a name, over the one shown.
    fn rename(&self, id: &str, source: &str, target: &str) -> Value {
        let terms = format!("/projects/{id}/terms");
        let list = self.call("GET", &terms, Value::Null);
        let mut names = list["terms"].as_array().unwrap().iter();
        let name = names.find(|name| name["source"] == source).unwrap();
        let path = format!("{terms}/{}", name["id"].as_str().unwrap());
        let body = json!({ "target": target, "expected": name["target"] });
        self.call("PUT", &path, body)["term"].clone()
    }

    fn status(&self, id: &str) -> Value {
        self.call("GET", &format!("/projects/{id}/status"), Value::Null)
    }

    /// Correct the only line that prevents the export.
    fn correct(&self, id: &str) {
        let check = self.call(
            "GET",
            &format!("/projects/{id}/check?filter=toCorrect"),
            Value::Null,
        );
        assert_eq!(check["toCorrect"], 1, "{check}");
        let line = &check["lines"][0];
        let path = format!("/projects/{id}/segments/{}", line["id"].as_str().unwrap());
        let body = json!({ "target": FIXED, "expected": line["target"] });
        let answer = self.call("PUT", &path, body);
        assert_eq!(answer["line"]["verdict"]["kind"], "ok", "{answer}");
    }
}

/// None when nothing listens any more.
fn send(method: &str, url: &str, key: &str, body: Value) -> Option<(u16, Value)> {
    block_on(async {
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut request = client
            .request(method.parse().unwrap(), url)
            .bearer_auth(key);
        if !body.is_null() {
            request = request.json(&body);
        }
        let reply = request.send().await.ok()?;
        Some((reply.status().as_u16(), reply.json().await.unwrap()))
    })
}

/// What the browser was asked to open.
fn opened(asked: &std::path::Path) -> String {
    let asked = std::fs::read_to_string(asked).unwrap();
    asked.strip_prefix("1|").unwrap().to_string()
}

/// The last address shown on a screen.
fn shown_address(screen: &str) -> String {
    let screen = plain(screen);
    let (_, address) = screen.rsplit_once("http://127.0.0.1:").expect("no address");
    let address = address.split_whitespace().next().unwrap();
    format!("http://127.0.0.1:{address}")
}

#[test]
fn everything_waits_for_the_page_then_goes_to_the_zip() {
    let (world, _server, mut menu) = blocked_menu();
    let asked = file_manager(&world, 0);
    let id = world.data(&["list"])["projects"][0]["id"].clone();
    let id = id.as_str().unwrap();
    let zip = world.path().join("mz/hoshi2star.zip");
    // `blocked_menu` chose to correct in the terminal: not here.
    menu.pick(&["Arrêter les corrections"], "Arrêter les corrections");
    menu.pick(&["Bloque encore", ACTIONS], "Tout faire");
    menu.pick(
        &["Corriger ces lignes maintenant ?"],
        "Oui, dans le navigateur",
    );
    menu.read(&["Page ouverte", WAIT, STOP]);
    let page = Page::enter(&opened(&asked));
    assert_eq!(
        page.session["target"],
        json!({ "projectId": id, "screen": "toCorrect" })
    );
    let status = page.call("GET", &format!("/projects/{id}/status"), Value::Null);
    assert_eq!(status["waiting"]["projectId"], id);

    // Too early: said, then asked again.
    menu.press("\r");
    menu.pick(
        &["Reste à corriger : 1 ligne.", WAIT, STOP],
        "Rouvrir la page",
    );
    menu.read(&["Page ouverte", WAIT, STOP]);
    let other = Page::enter(&opened(&asked));
    assert_eq!(other.base, page.base, "the same server");
    page.correct(id);
    assert!(!zip.exists());
    menu.press("\r");
    menu.read(&["→ Contrôler", "Le jeu est traduit", "Retour au menu"]);
    assert!(zip.is_file());
    let status = page.call("GET", &format!("/projects/{id}/status"), Value::Null);
    assert!(status["waiting"].is_null());
}

#[test]
fn escape_stops_there_without_the_zip() {
    let (world, _server, mut menu) = blocked_menu();
    let asked = file_manager(&world, 0);
    let id = world.query("SELECT id FROM projects").remove(0);
    menu.pick(&["Arrêter les corrections"], "Arrêter les corrections");
    menu.pick(&[ACTIONS], "Tout faire");
    menu.pick(
        &["Corriger ces lignes maintenant ?"],
        "Oui, dans le navigateur",
    );
    menu.read(&[WAIT, STOP]);
    menu.press("\u{1b}");
    let shown = menu.read(&["Arrêté avant l'export : 1 ligne", "1 à corriger)", ACTIONS]);

    // The count of the menu follows what the page writes.
    let page = Page::enter(&opened(&asked));
    menu.pick_in(&shown, REVIEW);
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let target = &Page::enter(&opened(&asked)).session["target"];
    assert_eq!(*target, json!({ "projectId": id, "screen": "toCorrect" }));
    page.correct(&id);
    menu.pick_in(&shown, REVIEW);
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let shown = plain(&shown);
    let (_, list) = shown.split_once("Page ouverte").unwrap();
    assert!(!list.contains("à corriger"), "{list}");
    let target = &Page::enter(&opened(&asked)).session["target"];
    assert_eq!(*target, json!({ "projectId": id, "screen": "lines" }));
    assert!(!world.path().join("mz/hoshi2star.zip").exists());
}

#[test]
fn the_page_opens_where_the_menu_is_and_stops_with_it() {
    let (world, _server, id) = ready();
    let asked = file_manager(&world, 0);
    let mut menu = Terminal::menu(&world);
    menu.pick(&[PROJECTS, OPEN], OPEN);
    menu.read(&[
        "Page ouverte",
        "La page du navigateur fonctionne",
        PROJECTS,
        "Quitter",
    ]);
    let page = Page::enter(&opened(&asked));
    assert_eq!(
        page.session["target"],
        json!({ "projectId": null, "screen": "lines" })
    );
    let title = &page.call("GET", "/projects", Value::Null)["projects"][0]["title"];

    menu.press("\r");
    let shown = menu.pick(
        &[
            "« Relire et corriger dans le navigateur »",
            ACTIONS,
            "Quitter",
        ],
        REVIEW,
    );
    assert!(
        plain(&shown).contains(title.as_str().unwrap()),
        "{title}: {shown}"
    );
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let target = &Page::enter(&opened(&asked)).session["target"];
    assert_eq!(*target, json!({ "projectId": id, "screen": "lines" }));

    // A run elsewhere: the page opens on it.
    let run = hold_project(&world, &id);
    menu.pick_in(&shown, REVIEW);
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let target = &Page::enter(&opened(&asked)).session["target"];
    assert_eq!(*target, json!({ "projectId": id, "screen": "progress" }));
    drop(run);

    // Leaving asks first: the page could not save any more.
    menu.pick_in(&shown, "Quitter");
    menu.pick(
        &["ne pourra plus rien enregistrer", "Quitter ?", "Non"],
        "Non",
    );
    assert!(page.try_call("GET", "/projects", Value::Null).is_some());
    menu.pick(&[PROJECTS, "Quitter"], "Quitter");
    menu.pick(&["Quitter ?", "Non"], "Oui");
    assert_eq!(menu.ended(), Some(0));
    assert!(page.try_call("GET", "/projects", Value::Null).is_none());
}

#[test]
fn a_page_never_opened_does_not_hold_the_user() {
    let (world, _server, _id) = ready();
    // No browser: the address is given.
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], REVIEW);
    let shown = menu.read(&[
        "Impossible d'ouvrir",
        "une seule fois",
        "Sans navigateur : « Plus d'options… », puis « Corriger sans navigateur… »",
        ACTIONS,
        "Quitter",
    ]);
    assert!(shown_address(&shown).contains("/#"));
    menu.pick_in(&shown, "Quitter");
    assert_eq!(menu.ended(), Some(0));
}

#[test]
fn the_lines_pointed_out_are_shown_in_the_page() {
    let (world, _server, id) = ready();
    world.data(&["translate", &id]);
    world.data(&["glossary", "add", &id, "回復薬", "Panacée"]);
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    without_browser(&mut menu);
    menu.pick(
        &["Voir les lignes signalées", "Retour"],
        "Voir les lignes signalées",
    );
    menu.pick(
        &["Voir dans le navigateur", "Garder ces lignes"],
        "Voir dans le navigateur",
    );
    menu.read(&["Page ouverte", "Garder ces lignes"]);
    let page = Page::enter(&opened(&asked));
    let target = json!({ "projectId": id, "screen": "pointedOut" });
    assert_eq!(page.session["target"], target);
    let path = format!("/projects/{id}/check?filter=pointedOut");
    let check = page.call("GET", &path, Value::Null);
    assert!(check["pointedOut"].as_i64() > Some(0), "{check}");
}

/// The browser cannot be opened: the whole way to the zip is in the terminal.
#[test]
fn without_a_browser_everything_is_corrected_in_the_terminal() {
    let (world, server, id) = ready();
    server.answer("リン", "Lynn");
    server.answer("魔法使いリン", "Rin the Wizard");
    let nowhere = "Le navigateur ne s'est pas ouvert";
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    // Enter each time: the page, then here.
    menu.choose(&["se contredisent", IN_PAGE, "Continuer ainsi"], 0);
    menu.choose(&["Impossible d'ouvrir", nowhere, STOP], 0);
    menu.choose(&["se contredisent", IN_PAGE, "Continuer ainsi"], 0);
    menu.answer(&["Traduction de リン"], "\u{8}\u{8}\u{8}\u{8}Rin");
    menu.pick(&["34 lignes à traduire", "Retour"], "Choisir un nombre");
    menu.answer(&["Combien de lignes ?"], "33");
    menu.pick(&["Lignes de ce lot", "à traduire. Combien ?", STOP], STOP);
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE segments SET target_text = 'Or perdu.' \
         WHERE source_text LIKE '%\\V[1]%'",
    );
    menu.choose(&["Arrêté ici", ACTIONS], 0);
    menu.choose(&["Corriger ces lignes maintenant ?", "Non"], 0);
    // The address may be used from there too.
    let shown = menu.pick(&[nowhere, STOP], "Donner une nouvelle adresse");
    let old = shown_address(&shown);
    let shown = menu.read(&[nowhere, STOP]);
    assert_ne!(shown_address(&shown), old);
    menu.press("\r");
    menu.choose(
        &["Que faire de cette ligne ?", "Arrêter les corrections"],
        0,
    );
    menu.answer(&["Traduction (vide : passer)"], " \\V[1] pièces");
    menu.read(&["ne bloque plus", "Le jeu est traduit", "Retour au menu"]);
    assert!(world.path().join("mz/hoshi2star.zip").is_file());
}

/// Read and corrected while the lines are being translated.
#[test]
fn everything_is_translated_with_the_page_open() {
    let (world, server, id) = ready();
    world.data(&["config", "set", "profile", "eco", "batch_size", "4"]);
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    let shown = menu.read(&["34 lignes à traduire", "Retour"]);
    server.slow_down(std::time::Duration::from_millis(500));
    menu.pick_in(&shown, "Tout traduire, et relire dans le navigateur");
    menu.read(&["Page ouverte", "Traduire tout ce qui reste"]);
    let page = Page::enter(&opened(&asked));
    let target = json!({ "projectId": id, "screen": "lines" });
    assert_eq!(page.session["target"], target);
    let lines = format!("/projects/{id}/segments");
    let read = || page.call("GET", &format!("{lines}?limit=200"), Value::Null)["lines"].clone();
    let find = |is_wanted: &dyn Fn(&Value) -> bool| {
        let lines = read();
        lines
            .as_array()
            .unwrap()
            .iter()
            .find(|line| is_wanted(line))
            .cloned()
    };
    let is_done = |line: &Value| line["target"] != "";
    wait_until("a first line", || find(&is_done).is_some());
    let write = |line: &Value| {
        let path = format!("{lines}/{}", line["id"].as_str().unwrap());
        let body = json!({ "target": "Relu ici.", "expected": line["target"] });
        page.try_call("PUT", &path, body).unwrap()
    };
    let (done, waiting) = (
        find(&is_done).unwrap(),
        find(&|line| !is_done(line)).unwrap(),
    );
    // Refused as long as its translation is awaited (CL-D9).
    let (status, answer) = write(&waiting);
    assert_eq!(status, 409, "{answer}");
    assert_eq!(write(&done).0, 200);
    server.slow_down(std::time::Duration::ZERO);
    menu.read(&["Le jeu est traduit", "Retour au menu"]);
    let source = done["source"].as_str().unwrap();
    assert_eq!(target_of(&world, &id, source), "Relu ici.");
    assert!(world.path().join("mz/hoshi2star.zip").is_file());
}

/// A zip that lets nobody read it before [`let_go`]: the export looks at the
/// previous one first, and stays there.
fn hold_export(zip: &std::path::Path) {
    let made = std::process::Command::new("mkfifo").arg(zip).status();
    assert!(made.unwrap().success());
}

fn let_go(zip: &std::path::Path) {
    drop(std::fs::File::options().write(true).open(zip).unwrap());
}

/// Ask for an export, and close the tab at once.
fn export_and_leave(page: &Page, id: &str) {
    let path = format!("{}/api/projects/{id}/export", page.base);
    let key = page.session["key"].as_str().unwrap();
    block_on(async {
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let asked = client.post(path).bearer_auth(key).send();
        let wait = std::time::Duration::from_millis(700);
        assert!(tokio::time::timeout(wait, asked).await.is_err());
    });
    assert_eq!(page.status(id)["export"]["running"], true);
}

#[test]
fn an_export_goes_to_its_end_without_its_tab() {
    let (world, _server, id) = ready();
    world.data(&["translate", &id]);
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], REVIEW);
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let page = Page::enter(&opened(&asked));
    let zip = world.path().join("mz/hoshi2star.zip");
    hold_export(&zip);
    export_and_leave(&page, &id);

    // One at a time, and nothing written meanwhile.
    let export = format!("/projects/{id}/export");
    let (status, answer) = page.try_call("POST", &export, Value::Null).unwrap();
    assert_eq!(
        (status, &answer["error"]["code"]),
        (409, &json!("export_running"))
    );
    let lines = format!("/projects/{id}/segments");
    let line = page.call("GET", &format!("{lines}?limit=1"), Value::Null)["lines"][0].clone();
    let path = format!("{lines}/{}", line["id"].as_str().unwrap());
    let body = json!({ "target": "Autre", "expected": line["target"] });
    let (status, answer) = page.try_call("PUT", &path, body).unwrap();
    assert_eq!(
        (status, &answer["error"]["code"]),
        (409, &json!("export_running"))
    );

    // The menu waits for it.
    menu.pick_in(&shown, "Quitter");
    menu.pick(&["Quitter ?", "Non"], "Oui");
    menu.read(&["n'est pas fini", "l'ancien zip"]);
    std::thread::sleep(std::time::Duration::from_secs(3));
    let_go(&zip);
    assert_eq!(menu.ended(), Some(0));
    let page_zip = std::fs::read(&zip).unwrap();

    // The zip of the terminal, byte for byte, and nothing beside it.
    std::fs::remove_file(&zip).unwrap();
    world.data(&["export", &id]);
    assert!(std::fs::read(&zip).unwrap() == page_zip);
    let files = std::fs::read_dir(world.path().join("mz")).unwrap();
    let names = files.map(|file| file.unwrap().file_name().to_string_lossy().into_owned());
    assert!(!names.collect::<String>().contains(".tmp"));
}

#[test]
fn everything_goes_on_after_an_export_of_the_page() {
    let (world, _server, mut menu) = blocked_menu();
    let asked = file_manager(&world, 0);
    let id = world.query("SELECT id FROM projects").remove(0);
    menu.pick(&["Arrêter les corrections"], "Arrêter les corrections");
    menu.pick(&[ACTIONS], "Tout faire");
    menu.pick(
        &["Corriger ces lignes maintenant ?"],
        "Oui, dans le navigateur",
    );
    menu.read(&[WAIT, STOP]);
    let page = Page::enter(&opened(&asked));
    let export = format!("/projects/{id}/export");
    let (status, refused) = page.try_call("POST", &export, Value::Null).unwrap();
    assert_eq!(status, 409);
    let error = &refused["error"];
    assert_eq!(error["code"], "export_critical_qa");
    assert_eq!(error["details"]["criticalCount"], 1);
    page.correct(&id);
    let zip = world.path().join("mz/hoshi2star.zip");
    hold_export(&zip);
    export_and_leave(&page, &id);
    menu.press("\r");
    menu.read(&["La page exporte ce jeu", WAIT, STOP]);
    let_go(&zip);
    wait_until("the zip", || page.status(&id)["export"]["running"] == false);
    // What a tab opened since can show.
    let done = page.status(&id)["export"]["answer"].clone();
    assert_eq!(done["zipPath"], zip.to_str().unwrap(), "{done}");
    let again = page.call("POST", &export, Value::Null);
    assert_eq!(again["unchanged"], true);

    let folder = page.call(
        "POST",
        &format!("/projects/{id}/export/folder"),
        Value::Null,
    );
    assert_eq!(folder["opened"], true);
    assert_eq!(opened(&asked), folder["folder"].as_str().unwrap());

    menu.press("\r");
    menu.read(&["Rien de nouveau depuis le dernier zip", "Retour au menu"]);
}

#[test]
fn games_with_the_same_title_are_told_apart() {
    let world = World::new();
    for folder in ["petit-jeu", "petit-jeu-2"] {
        world.open(&world.game_named("mz", folder));
    }
    let table = world.run(&["list"]).stdout;
    let names = |text: &str, name: &str| text.lines().any(|line| line.contains(name));
    assert!(
        names(&table, "· petit-jeu ") && names(&table, "· petit-jeu-2"),
        "{table}"
    );
    let menu = Terminal::menu(&world);
    let shown = plain(&menu.read(&[PROJECTS, "Quitter"]));
    let ends = |end: &str| shown.lines().any(|line| line.trim_end().ends_with(end));
    assert!(ends("· petit-jeu") && ends("· petit-jeu-2"), "{shown}");
}

#[test]
fn web_serves_the_page_until_ctrl_c() {
    let (world, _server, id) = ready();
    let read = |world: &World, name: &str| {
        std::fs::read_to_string(world.path().join(name)).unwrap_or_default()
    };
    let errors = std::fs::File::create(world.path().join("errors")).unwrap();
    let mut child = world
        .command(&["web", &id[..8], "--no-open"])
        .env("HOSHI2STAR_API_KEY", "sk-never-shown")
        .stdout(Stdio::null())
        .stderr(errors)
        .spawn()
        .unwrap();
    wait_until("the address", || read(&world, "errors").contains("Ctrl+C"));
    let page = Page::enter(&shown_address(&read(&world, "errors")));
    assert_eq!(page.session["target"]["projectId"], id);
    assert!(!read(&world, "errors").contains("sk-never-shown"));
    assert!(!page.session.to_string().contains("sk-never-shown"));
    let interrupted = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(interrupted.success());
    assert_eq!(ended(&mut child), Some(0));
    assert!(page.try_call("GET", "/projects", Value::Null).is_none());

    let refused = finish(world.command(&["--json", "web"]).spawn().unwrap());
    assert_eq!(
        (refused.code, refused.error_code().as_str()),
        (2, "no_json")
    );
    let unknown = world.run(&["web", "nothing"]);
    assert_eq!(unknown.code, 2);
}

const IN_PAGE: &str = "Relire dans le navigateur";
const AGAIN: &str = "Les retraduire maintenant";

fn target_of(world: &World, id: &str, source: &str) -> String {
    let found = world.data(&["segments", id, "--search", source]);
    let lines = found["segments"].as_array().unwrap();
    let line = lines.iter().find(|line| line["source"] == source);
    line.unwrap()["target"].as_str().unwrap().to_string()
}

#[test]
fn names_that_contradict_are_corrected_in_the_page_before_the_lines() {
    let (world, server, id) = ready();
    server.answer("リン", "Lynn");
    server.answer("魔法使いリン", "Rin the Wizard");
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    menu.choose(&[ACTIONS], 0);
    menu.pick(&["se contredisent", IN_PAGE, "Continuer ainsi"], IN_PAGE);
    menu.read(&["Page ouverte", WAIT, STOP]);
    let page = Page::enter(&opened(&asked));
    let target = json!({ "projectId": id, "screen": "names" });
    assert_eq!(page.session["target"], target);
    assert_eq!(page.status(&id)["waiting"]["screen"], "names");
    let list = page.call("GET", &format!("/projects/{id}/terms"), Value::Null);
    assert_eq!(list["contradictory"], 1, "{list}");

    // Nothing corrected: the question comes back.
    menu.press("\r");
    menu.pick(&["se contredisent", IN_PAGE, "Continuer ainsi"], IN_PAGE);
    menu.read(&["Page ouverte", WAIT, STOP]);
    page.rename(&id, "リン", "Rin");
    menu.press("\r");
    // No line was translated without it yet: nothing to ask.
    let shown = menu.choose(&["34 lignes à traduire", "Retour"], 0);
    assert!(!plain(&shown).contains(AGAIN), "{shown}");
    menu.read(&["34 traduites", "Le jeu est traduit", "Retour au menu"]);
    assert!(page.status(&id)["waiting"].is_null());
    assert_eq!(target_of(&world, &id, "魔法使いリン"), "Rin the Wizard");
}

#[test]
fn the_lines_without_the_names_of_the_page_are_offered_once() {
    let (world, server, id, _game) = translated();
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    without_browser(&mut menu);
    menu.pick(&["Relire les noms", "Retour"], "Relire les noms");
    menu.pick(&["Choisis un nom", IN_PAGE], IN_PAGE);
    menu.read(&["Page ouverte", WAIT, STOP]);
    let page = Page::enter(&opened(&asked));
    // Three names, one corrected twice, and one put back as it was.
    assert!(page.rename(&id, "案内人", "Portier")["linesToRedo"].as_i64() > Some(0));
    page.rename(&id, "案内人", "Guide du village");
    let gold = page.rename(&id, "ゴールド", "Or fin");
    assert!(gold["linesToRedo"].as_i64() > Some(0), "{gold}");
    page.rename(&id, "リン", "Lynn");
    // As `translated` made it.
    page.rename(&id, "リン", "Rin");
    menu.press("\r");
    let shown = plain(&menu.read(&["Noms corrigés dans la page", AGAIN, "Non"]));
    assert!(shown.contains("案内人 → Guide du village : "), "{shown}");
    assert!(shown.contains("ゴールド → Or fin : "), "{shown}");
    assert!(!shown.contains("リン →"), "{shown}");
    let others = "SELECT id || target_text FROM segments WHERE id NOT IN \
         (SELECT segment_id FROM terminology_occurrences o JOIN terminology_entries e \
          ON e.id = o.entry_id WHERE e.canonical_text IN ('案内人', 'ゴールド')) ORDER BY id";
    let untouched = world.query(others);
    let calls = server.calls().len();
    menu.pick_in(&shown, "Oui");
    menu.read(&["Choisis un nom", IN_PAGE, "Retour"]);
    assert_eq!(target_of(&world, &id, "案内人"), "Guide du village");
    assert!(server.calls().len() >= calls);
    assert_eq!(world.query(others), untouched);
    // Asked once: the page no longer says so either.
    let list = page.call("GET", &format!("/projects/{id}/terms"), Value::Null);
    assert_eq!(list["linesToRedo"], 0, "{list}");
}

/// The tab, and even the program that serves it, may be gone: the menu knows.
#[test]
fn names_of_a_closed_page_are_asked_about_later_and_may_be_left() {
    let (world, server, id, _game) = translated();
    let asked = file_manager(&world, 0);
    let mut menu = project_menu(&world);
    menu.pick(&[ACTIONS], REVIEW);
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let page = Page::enter(&opened(&asked));
    page.rename(&id, "案内人", "Portier");
    drop(page);
    let texts = "SELECT target_text FROM segments ORDER BY id";
    let (before, calls) = (world.query(texts), server.calls().len());
    menu.pick_in(&shown, "Plus d'options…");
    menu.pick(&["Corriger sans navigateur…", "Retour"], "Corriger sans");
    menu.pick(&["Relire les noms", "Retour"], "Relire les noms");
    menu.pick(&["案内人 → Portier", AGAIN, "Non"], "Non");
    menu.pick(&["Laissées telles quelles", "Choisis un nom"], "Retour");
    menu.pick(&["Relire les noms", "Retour"], "Relire les noms");
    let shown = menu.read(&["Choisis un nom", IN_PAGE]);
    assert!(!plain(&shown).contains(AGAIN), "{shown}");
    assert_eq!(world.query(texts), before);
    assert_eq!(server.calls().len(), calls);
}

/// Without the menu, nobody asks: the command is given.
#[test]
fn web_says_how_to_translate_again_the_lines_without_a_name() {
    let (world, _server, id, _game) = translated();
    let log = world.path().join("log");
    let file = std::fs::File::create(&log).unwrap();
    let mut child = world
        .command(&["web", &id, "--no-open"])
        .stdout(file.try_clone().unwrap())
        .stderr(file)
        .spawn()
        .unwrap();
    let read = || std::fs::read_to_string(&log).unwrap();
    wait_until("the address", || read().contains("Ctrl+C"));
    let page = Page::enter(&shown_address(&read()));
    page.rename(&id, "案内人", "Portier");
    let pid = child.id().to_string();
    let interrupted = std::process::Command::new("kill")
        .args(["-INT", &pid])
        .status();
    assert!(interrupted.unwrap().success());
    assert_eq!(ended(&mut child), Some(0));
    let command = format!("translate {} --again '案内人'", &id[..8]);
    assert!(plain(&read()).contains(&command), "{}", read());
}
