//! The page of the browser, from the terminal: where it opens, how the menu
//! waits for it, and `web`. The page itself is played by requests.

use std::process::Stdio;

use serde_json::{json, Value};

use crate::menu::{blocked_menu, file_manager, hold_project, project_menu, ready};
use crate::terminal::{ended, plain, wait_until, Terminal};
use crate::world::{block_on, finish, World};

const PROJECTS: &str = "Réglages (serveur";
const ACTIONS: &str = "Changer de projet";
const OPEN: &str = "Ouvrir dans le navigateur";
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
        "Corriger dans le navigateur",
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
        "Corriger dans le navigateur",
    );
    menu.read(&[WAIT, STOP]);
    menu.press("\u{1b}");
    let shown = menu.read(&["Arrêté avant l'export : 1 ligne", "bloquées (1)", ACTIONS]);

    // The count of the menu follows what the page writes.
    let page = Page::enter(&opened(&asked));
    menu.pick_in(&shown, "Relire et corriger");
    page.correct(&id);
    menu.pick(&["Voir les lignes signalées", "Retour"], "Retour");
    let shown = menu.read(&["Relire et corriger", ACTIONS, "Quitter"]);
    assert!(!plain(&shown).contains("bloquées"), "{shown}");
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
    let shown = menu.pick(&["« Ouvrir dans le navigateur »", ACTIONS, "Quitter"], OPEN);
    assert!(
        plain(&shown).contains(title.as_str().unwrap()),
        "{title}: {shown}"
    );
    let shown = menu.read(&["Page ouverte", ACTIONS, "Quitter"]);
    let target = &Page::enter(&opened(&asked)).session["target"];
    assert_eq!(*target, json!({ "projectId": id, "screen": "lines" }));

    // A run elsewhere: the page opens on it.
    let run = hold_project(&world, &id);
    menu.pick_in(&shown, OPEN);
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
    menu.pick(&[ACTIONS], OPEN);
    let shown = menu.read(&["Impossible d'ouvrir", "une seule fois", ACTIONS, "Quitter"]);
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
    menu.pick(&[ACTIONS], "Relire et corriger");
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
    menu.pick(&[ACTIONS], OPEN);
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
        "Corriger dans le navigateur",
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
