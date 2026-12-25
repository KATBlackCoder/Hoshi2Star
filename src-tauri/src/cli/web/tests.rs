//! The server as a browser, another site or another program would meet it:
//! requests are written by hand, so that nothing completes their headers.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use serde_json::{json, Value};

use super::access::CONTENT_POLICY;
use super::link::{Link, Waiting};
use super::server::Server;
use super::{Screen, Target};
use crate::cli::output::{Lang, Ui};
use crate::cli::segments::blocked;
use crate::cli::Context;
use crate::core::project_lock::ProjectLock;
use crate::state::AppState;

const SECRET: &str = "sk-a-secret-of-the-user";
const GAME: &str = "/home/someone/games/rin";

struct Site {
    context: Context,
    state: AppState,
    link: Arc<Link>,
    server: Server,
    port: u16,
    _dir: tempfile::TempDir,
}

struct Reply {
    status: u16,
    head: String,
    body: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|_| panic!("{}", self.body))
    }

    fn code(&self) -> String {
        self.json()["error"]["code"].as_str().unwrap().to_string()
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().find_map(|line| {
            let (found, value) = line.split_once(": ")?;
            found.eq_ignore_ascii_case(name).then_some(value)
        })
    }
}

impl Site {
    /// Two projects; `p` holds `lines`: identifier, source, target, status.
    async fn with(lines: &[(&str, &str, &str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let ui = Ui::new(
            Lang::Fr,
            false,
            true,
            "hoshi2star-cli".to_string(),
            Some(SECRET.to_string()),
        );
        let context = Context {
            ui,
            data_dir: dir.path().to_path_buf(),
            in_menu: true,
        };
        let state = context.state().await.unwrap();
        for id in ["p", "other"] {
            sqlx::query(
                "INSERT INTO projects (id, name, engine, game_path, source_language, \
                                       target_language) VALUES (?, 'Rin', 'mv_mz', ?, 'ja', 'fr')",
            )
            .bind(id)
            .bind(format!("{GAME}-{id}"))
            .execute(&state.db)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
                 VALUES ('f-' || ?1, ?1, 'Map001.json', ?2, 'map')",
            )
            .bind(id)
            .bind(format!("{GAME}-{id}/data/Map001.json"))
            .execute(&state.db)
            .await
            .unwrap();
        }
        let mut tx = state.db.begin().await.unwrap();
        for (id, source, target, status) in lines {
            sqlx::query(
                "INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, \
                                       status) VALUES (?1, 'f-p', '/' || ?1, ?2, ?3, ?4)",
            )
            .bind(id)
            .bind(source)
            .bind(target)
            .bind(status)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();
        let link = Arc::new(Link::default());
        let server = Server::start(&context, Arc::clone(&link)).await.unwrap();
        let address = server.address(Target::default(), None);
        let port = address["http://127.0.0.1:".len()..]
            .split_once('/')
            .unwrap()
            .0
            .parse()
            .unwrap();
        Self {
            context,
            state,
            link,
            server,
            port,
            _dir: dir,
        }
    }

    /// Exactly these lines, then a body.
    fn raw(&self, head: &[&str], body: &str) -> Reply {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let mut request = head.join("\r\n");
        request.push_str("\r\nConnection: close\r\n");
        request.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
        // A refusal may come before the whole body is read.
        let _ = stream.write_all(request.as_bytes());
        let mut answer = Vec::new();
        let _ = stream.read_to_end(&mut answer);
        let answer = String::from_utf8_lossy(&answer).into_owned();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        Reply {
            status: head.split(' ').nth(1).unwrap().parse().unwrap(),
            head: head.to_string(),
            body: body.to_string(),
        }
    }

    fn host(&self) -> String {
        format!("Host: 127.0.0.1:{}", self.port)
    }

    /// What the page sends, with its key.
    fn send(&self, key: &str, line: &str, body: Option<Value>) -> Reply {
        let (request, host) = (format!("{line} HTTP/1.1"), self.host());
        let key = format!("Authorization: Bearer {key}");
        let origin = format!("Origin: http://127.0.0.1:{}", self.port);
        let mut head = vec![request.as_str(), &host, &key, &origin];
        if body.is_some() {
            head.push("Content-Type: application/json");
        }
        let body = body.map_or_else(String::new, |body| body.to_string());
        self.raw(&head, &body)
    }

    fn get(&self, key: &str, path: &str) -> Value {
        let reply = self.send(key, &format!("GET /api/projects/p{path}"), None);
        assert_eq!(reply.status, 200, "{path}: {}", reply.body);
        reply.json()
    }

    fn enter(&self, target: Target) -> Value {
        let address = self.server.address(target, None);
        let (_, ticket) = address.split_once("/#").unwrap();
        let reply = self.send("", "POST /api/session", Some(json!({ "ticket": ticket })));
        assert_eq!(reply.status, 200, "{}", reply.body);
        reply.json()
    }

    fn key(&self) -> String {
        self.enter(Target::default())["key"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn correct(&self, key: &str, id: &str, expected: &str, target: &str) -> Reply {
        self.send(
            key,
            &format!("PUT /api/projects/p/segments/{id}"),
            Some(json!({ "target": target, "expected": expected })),
        )
    }

    /// A name the model translated, if `target` is not empty, in these lines.
    async fn name(&self, source: &str, target: &str, part: &str, lines: &[&str]) {
        let mut tx = self.state.db.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO terminology_entries (id, source_language, canonical_text, \
                normalized_text, part_of_speech, semantic_type, status, origin, confidence) \
             VALUES ('t-' || ?1, 'ja', ?1, ?1, ?2, 'general', 'active', 'lindera', 0.8)",
        )
        .bind(source)
        .bind(part)
        .execute(&mut *tx)
        .await
        .unwrap();
        if !target.is_empty() {
            sqlx::query(
                "INSERT INTO terminology_translations (id, entry_id, target_language, project_id, \
                    target_text, enforcement, confidence, provider_id, model) \
                 VALUES ('tt-' || ?1, 't-' || ?1, 'fr', 'p', ?2, 'preferred', 0.9, 'x', 'm')",
            )
            .bind(source)
            .bind(target)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        for line in lines {
            sqlx::query(
                "INSERT INTO terminology_occurrences (entry_id, project_id, segment_id, \
                    surface_text, engine_kind) VALUES ('t-' || ?1, 'p', ?2, ?1, 'dialogue')",
            )
            .bind(source)
            .bind(line)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();
    }

    async fn target(&self, id: &str) -> String {
        sqlx::query_scalar("SELECT target_text FROM segments WHERE id = ?")
            .bind(id)
            .fetch_one(&self.state.db)
            .await
            .unwrap()
    }

    async fn memory(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT target_text FROM tm_entries")
            .fetch_all(&self.state.db)
            .await
            .unwrap()
    }
}

const LINES: [(&str, &str, &str, &str); 4] = [
    ("s1", "剣", "Epee", "translated"),
    ("s2", "\\C[1]犬", "Chien", "translated"),
    ("s3", "猫", "", "untranslated"),
    ("s4", "鳥", "Oiseau", "translated"),
];

/// Every route, with what it takes.
fn routes() -> Vec<(&'static str, Option<Value>)> {
    vec![
        ("GET /api/projects", None),
        ("GET /api/projects/p/status", None),
        ("GET /api/projects/p/files", None),
        ("GET /api/projects/p/segments", None),
        ("GET /api/projects/p/check?filter=toCorrect", None),
        ("GET /api/projects/p/check?filter=pointedOut", None),
        ("GET /api/projects/p/segments/s1/context", None),
        ("GET /api/projects/p/segments?term=none", None),
        ("GET /api/projects/p/terms", None),
        (
            "PUT /api/lines-per-page",
            Some(json!({ "linesPerPage": 100 })),
        ),
        (
            "PUT /api/projects/p/position",
            Some(json!({ "segmentId": "s1" })),
        ),
        (
            "PUT /api/projects/p/segments/s1",
            Some(json!({ "target": "Épée", "expected": "Epee" })),
        ),
        ("POST /api/projects/p/segments/s1/undo", None),
        (
            "POST /api/projects/p/terms",
            Some(json!({ "source": "鳥", "target": "Oiseau" })),
        ),
        (
            "PUT /api/projects/p/terms/t-犬",
            Some(json!({ "target": "Rex", "expected": "Chien" })),
        ),
        (
            "DELETE /api/projects/p/terms/t-犬",
            Some(json!({ "expected": "Rex" })),
        ),
    ]
}

/// What the routes above are about.
async fn site_of_routes() -> Site {
    let site = Site::with(&LINES).await;
    site.name("犬", "Chien", "proper_noun", &["s2"]).await;
    site
}

/// The ones that write a zip, or say where it is. With the status of the last
/// request of a test: a line is not translated, and there is no game folder.
const EXPORT_ROUTES: [(&str, u16); 2] = [
    ("POST /api/projects/p/export", 409),
    ("POST /api/projects/p/export/folder", 200),
];

#[tokio::test]
async fn nothing_is_answered_without_the_key() {
    let site = site_of_routes().await;
    let key = site.key();
    let exports = EXPORT_ROUTES.map(|(route, _)| (route, None));
    for (route, body) in routes().into_iter().chain(exports) {
        for wrong in ["", "x", &key[1..]] {
            let reply = site.send(wrong, route, body.clone());
            assert_eq!(
                (reply.status, reply.code().as_str()),
                (401, "session_required")
            );
        }
        // Not in the address, nor in a cookie.
        let line = format!("{route} HTTP/1.1");
        let cookie = format!("Cookie: key={key}; Authorization=Bearer {key}");
        let reply = site.raw(&[&line, &site.host(), &cookie], "");
        assert_eq!(reply.status, 401, "{route}");
    }
    for unknown in ["GET /api/nothing", "DELETE /api/projects/p", "GET /api"] {
        assert_ne!(site.send("", unknown, None).status, 200, "{unknown}");
    }
    assert_eq!(site.target("s1").await, "Epee");
    // The same requests with the key, in the order of the list.
    for (route, body) in routes() {
        let reply = site.send(&key, route, body);
        assert_eq!(reply.status, 200, "{route}: {}", reply.body);
    }
    for (route, status) in EXPORT_ROUTES {
        let reply = site.send(&key, route, None);
        assert_eq!(reply.status, status, "{route}: {}", reply.body);
    }
}

#[tokio::test]
async fn another_site_or_another_name_is_refused_even_with_the_key() {
    let site = site_of_routes().await;
    let key = format!("Authorization: Bearer {}", site.key());
    let (port, host) = (site.port, site.host());
    let others = EXPORT_ROUTES.map(|(route, _)| (route, None));
    let others = others.into_iter().chain([("GET /", None)]);
    for (route, _) in routes().into_iter().chain(others) {
        let line = format!("{route} HTTP/1.1");
        for wrong in [
            format!("Host: localhost:{port}"),
            format!("Host: attacker.example:{port}"),
            "Host: 127.0.0.1".to_string(),
        ] {
            let reply = site.raw(&[&line, &wrong, &key], "");
            assert_eq!((reply.status, reply.code().as_str()), (403, "wrong_host"));
        }
        for wrong in ["https://attacker.example", "http://localhost:1420", "null"] {
            let origin = format!("Origin: {wrong}");
            let reply = site.raw(&[&line, &host, &key, &origin], "");
            assert_eq!((reply.status, reply.code().as_str()), (403, "wrong_origin"));
        }
    }
    assert_eq!(site.target("s1").await, "Epee");
}

#[tokio::test]
async fn no_other_site_is_allowed_to_read() {
    let site = Site::with(&LINES).await;
    let origin = "Origin: https://attacker.example";
    let asked = "Access-Control-Request-Method: PUT";
    let replies = [
        site.raw(
            &[
                "OPTIONS /api/projects HTTP/1.1",
                &site.host(),
                origin,
                asked,
            ],
            "",
        ),
        site.raw(&["OPTIONS /api/projects HTTP/1.1", &site.host(), asked], ""),
        site.send(&site.key(), "GET /api/projects", None),
    ];
    for reply in replies {
        assert!(!reply.head.to_lowercase().contains("access-control-"));
    }
}

#[tokio::test]
async fn every_answer_has_the_policy_of_the_page() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    let wrong_host = site.raw(&["GET / HTTP/1.1", "Host: attacker.example"], "");
    let replies = [
        ("page", site.send("", "GET /", None)),
        ("no file", site.send("", "GET /nothing.js", None)),
        ("no key", site.send("", "GET /api/projects", None)),
        ("answer", site.send(&key, "GET /api/projects", None)),
        ("wrong host", wrong_host),
    ];
    for (name, reply) in replies {
        assert_eq!(
            reply.header("content-security-policy"),
            Some(CONTENT_POLICY),
            "{name}"
        );
        assert_eq!(reply.header("x-frame-options"), Some("DENY"), "{name}");
        assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
        assert_eq!(reply.header("referrer-policy"), Some("no-referrer"));
        assert_eq!(reply.header("cache-control"), Some("no-store"), "{name}");
        assert_eq!(reply.header("set-cookie"), None, "{name}");
    }
    assert!(!CONTENT_POLICY.contains("unsafe"));
    assert!(!CONTENT_POLICY.contains('*'));
}

#[tokio::test]
async fn a_ticket_opens_the_page_once() {
    let site = Site::with(&LINES).await;
    assert!(!site.server.was_opened());
    let target = Target {
        project_id: Some("p".to_string()),
        screen: Screen::ToCorrect,
    };
    let address = site.server.address(target, None);
    let (_, ticket) = address.split_once("/#").unwrap();
    // The page itself gives nothing, and does not use the ticket.
    assert_eq!(site.send("", "GET /", None).status, 200);
    let enter = || site.send("", "POST /api/session", Some(json!({ "ticket": ticket })));
    let entered = enter().json();
    assert_eq!(
        entered["target"],
        json!({ "projectId": "p", "screen": "toCorrect" })
    );
    assert_eq!(entered["language"], "fr");
    assert_eq!(entered["theme"], "dark");
    assert!(site.server.was_opened());
    let again = enter();
    assert_eq!(
        (again.status, again.code().as_str()),
        (401, "ticket_refused")
    );
    // Nor without the type that a form of another site cannot send.
    let body = json!({ "ticket": "x" }).to_string();
    let reply = site.raw(&["POST /api/session HTTP/1.1", &site.host()], &body);
    assert_eq!(reply.status, 415);
}

#[tokio::test]
async fn neither_the_api_key_nor_a_folder_is_given() {
    let site = site_of_routes().await;
    std::fs::write(
        site.context.data_dir.join("settings.json"),
        json!({ "ollamaUrl": "http://user:password@server.example/v1" }).to_string(),
    )
    .unwrap();
    let entered = site.enter(Target::default());
    let key = entered["key"].as_str().unwrap().to_string();
    let mut seen = entered.to_string();
    for (route, body) in routes() {
        seen.push_str(&site.send(&key, route, body).body);
    }
    // Two games of one title are told apart by the name of their folder only.
    for hidden in [SECRET, "server.example", GAME, "/data/"] {
        assert!(!seen.contains(hidden), "{hidden}");
    }
    assert!(seen.contains("rin-p") && seen.contains("rin-other"));
    let site_error = "refused with sk-a-secret-of-the-user in it";
    assert!(!site.context.ui.masked(site_error).contains(SECRET));
}

#[tokio::test]
async fn what_is_asked_and_given_is_limited() {
    let ids: Vec<String> = (0..250).map(|number| format!("n{number:03}")).collect();
    let lines: Vec<_> = ids
        .iter()
        .map(|id| (id.as_str(), "猫", "", "untranslated"))
        .collect();
    let site = Site::with(&lines).await;
    let key = site.key();
    for path in [
        "/segments",
        "/segments?limit=100000",
        "/check?filter=toCorrect&limit=100000",
    ] {
        let found = site.get(&key, path);
        assert_eq!(found["total"], 250, "{path}");
        assert_eq!(found["lines"].as_array().unwrap().len(), 200, "{path}");
    }
    let last = site.get(&key, "/check?filter=toCorrect&known=1&offset=200");
    assert_eq!(last["number"], 1, "the same check");
    assert_eq!(last["lines"].as_array().unwrap().len(), 50);
    assert_eq!(last["lines"][49]["id"], "n249");
    // A check that is no longer the last one is made again.
    let same = site.get(&key, "/check?filter=toCorrect&known=9&offset=249");
    assert_eq!(
        (&same["number"], &same["lines"][0]["id"]),
        (&json!(2), &json!("n249"))
    );

    let reply = site.correct(&key, "n000", "", &"a".repeat(300 * 1024));
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (413, "request_too_large")
    );
    assert_eq!(site.target("n000").await, "");
    for wrong in [
        "GET /api/projects/p/segments?offset=-1",
        "GET /api/projects/p/segments?path=/etc/passwd",
        "GET /api/projects/p/check?filter=all",
    ] {
        assert_eq!(
            site.send(&key, wrong, None).code(),
            "invalid_input",
            "{wrong}"
        );
    }
    // The text that was shown is not an option.
    let line = "PUT /api/projects/p/segments/n000";
    let reply = site.send(&key, line, Some(json!({ "target": "Chat" })));
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (422, "invalid_input")
    );
}

#[tokio::test]
async fn texts_are_given_as_they_are_and_only_as_json() {
    let hostile = "<img src=x onerror=alert(1)></script>";
    let site = Site::with(&[("s1", hostile, hostile, "translated")]).await;
    let key = site.key();
    let reply = site.send(&key, "GET /api/projects/p/segments", None);
    assert_eq!(reply.header("content-type"), Some("application/json"));
    assert_eq!(reply.json()["lines"][0]["source"], hostile);
    // Not even in an error, where a name comes from the address.
    let reply = site.send(&key, "GET /api/projects/%3Cscript%3E/status", None);
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (404, "project_not_found")
    );
    assert!(!reply.body.contains("script"));
}

#[tokio::test]
async fn only_the_exact_project_and_its_lines_are_reached() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    let wrong = [
        ("GET /api/projects/oth/status", "project_not_found"),
        ("GET /api/projects/Rin/status", "project_not_found"),
        (
            "GET /api/projects/other/segments/s1/context",
            "unknown_segment",
        ),
        ("GET /api/nothing", "unknown_route"),
    ];
    for (route, code) in wrong {
        let reply = site.send(&key, route, None);
        assert_eq!(
            (reply.status, reply.code().as_str()),
            (404, code),
            "{route}"
        );
    }
    let reply = site.send(
        &key,
        "PUT /api/projects/other/segments/s1",
        Some(json!({ "target": "Épée", "expected": "Epee" })),
    );
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (404, "unknown_segment")
    );
    let reply = site.send(
        &key,
        "PUT /api/projects/other/position",
        Some(json!({ "segmentId": "s1" })),
    );
    assert_eq!(reply.code(), "unknown_segment");
    assert_eq!(site.target("s1").await, "Epee");
}

#[tokio::test]
async fn a_correction_is_written_refused_over_another_text_and_undone() {
    let site = Site::with(&LINES).await;
    let (mine, other) = (site.key(), site.key());
    let counting = site.link.counting();
    site.link.counted(counting, 2);

    let reply = site.correct(&mine, "s1", "Epee", "Épée");
    assert_eq!(reply.status, 200, "{}", reply.body);
    let line = &reply.json()["line"];
    assert_eq!(
        (&line["target"], &line["verdict"]["kind"]),
        (&json!("Épée"), &json!("ok"))
    );
    assert_eq!(site.link.blocked(), None, "the menu counts again");
    assert_eq!(site.memory().await, ["Épée"]);

    // Another tab still shows the previous text.
    let reply = site.correct(&other, "s1", "Epee", "Lame");
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (409, "segment_changed")
    );
    assert_eq!(reply.json()["error"]["details"]["target"], "Épée");
    assert_eq!(site.target("s1").await, "Épée");

    // It cannot undo what it did not write.
    let undo = "POST /api/projects/p/segments/s1/undo";
    assert_eq!(site.send(&other, undo, None).code(), "nothing_to_undo");
    let elsewhere = "POST /api/projects/p/segments/s4/undo";
    assert_eq!(site.send(&mine, elsewhere, None).code(), "nothing_to_undo");
    let undone = site.send(&mine, undo, None);
    assert_eq!(undone.status, 200, "{}", undone.body);
    assert_eq!(undone.json()["line"]["target"], "Epee");
    assert!(site.memory().await.is_empty());
    assert_eq!(site.send(&mine, undo, None).code(), "nothing_to_undo");

    // A line written again since stays as it is.
    site.correct(&mine, "s1", "Epee", "Épée");
    site.correct(&other, "s1", "Épée", "Lame");
    let reply = site.send(&mine, undo, None);
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (409, "segment_changed")
    );
    assert_eq!(site.target("s1").await, "Lame");
}

#[tokio::test]
async fn the_page_and_the_terminal_count_the_same_lines() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    let check = site.get(&key, "/check?filter=toCorrect");
    let menu = blocked(&site.context, "p").await.unwrap();
    assert_eq!(check["toCorrect"], menu.total);
    let ids = |lines: &Value| -> Vec<String> {
        let lines = lines["lines"].as_array().unwrap().iter();
        lines
            .map(|line| line["id"].as_str().unwrap().to_string())
            .collect()
    };
    let shown: Vec<String> = menu.lines.iter().map(|line| line.id.clone()).collect();
    assert_eq!(ids(&check), shown);
    assert_eq!(ids(&check), ["s2", "s3"]);
    // With the same words.
    for (line, blocked) in check["lines"].as_array().unwrap().iter().zip(&menu.lines) {
        let reasons = json!(blocked.reasons(Lang::Fr));
        assert_eq!(
            line["verdict"],
            json!({ "kind": "toCorrect", "reasons": reasons })
        );
    }
    // Of the lines a page shows, in its order.
    let shown = site.get(&key, "/check?known=1&ids=s1,s3,s2,unknown");
    assert_eq!(
        (&shown["number"], &shown["toCorrect"]),
        (&json!(1), &json!(2))
    );
    let kinds: Vec<&Value> = shown["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| &line["verdict"]["kind"])
        .collect();
    assert_eq!(kinds, ["ok", "toCorrect", "toCorrect"]);
    // The verdict of a line alone is the one of the control.
    let reply = site.correct(&key, "s2", "Chien", "\\C[1]Chien");
    assert_eq!(reply.json()["line"]["verdict"]["kind"], "ok");
    let reply = site.correct(&key, "s3", "", "Chat");
    assert_eq!(reply.json()["line"]["verdict"]["kind"], "ok");
    assert_eq!(site.get(&key, "/check?filter=toCorrect")["toCorrect"], 0);
    assert_eq!(blocked(&site.context, "p").await.unwrap().total, 0);
    let reply = site.correct(&key, "s4", "Oiseau", "");
    assert_eq!(reply.json()["line"]["verdict"]["kind"], "toCorrect");
    assert_eq!(blocked(&site.context, "p").await.unwrap().total, 1);
}

#[tokio::test]
async fn more_than_the_lines_of_the_menu_are_counted_once() {
    let ids: Vec<String> = (0..600).map(|number| format!("n{number:03}")).collect();
    // The last ones hold a text all the same, with an error.
    let lines: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(number, id)| match number {
            0..=589 => (id.as_str(), "猫", "", "untranslated"),
            _ => (id.as_str(), "\\C[1]猫", "Chat", "untranslated"),
        })
        .collect();
    let site = Site::with(&lines).await;
    let menu = blocked(&site.context, "p").await.unwrap();
    assert_eq!(menu.total, 600);
    let check = site.get(&site.key(), "/check?filter=toCorrect");
    assert_eq!(check["toCorrect"], 600);
}

#[tokio::test]
async fn a_file_goes_with_every_filter_and_a_number_never_changes() {
    let site = Site::with(&LINES).await;
    sqlx::query(
        "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) VALUES \
             ('f-a', 'p', 'Actors.json', '/home/someone/games/rin-p/data/Actors.json', 'data'), \
             ('f-e', 'p', 'Empty.json', '/home/someone/games/rin-p/data/Empty.json', 'data'); \
         INSERT INTO segments (id, source_file_id, json_key, source_text, target_text, status) \
         VALUES ('a1', 'f-a', '/a1', '犬', '', 'untranslated'), \
                ('a2', 'f-a', '/a2', '\\C[1]猫', 'Chat', 'translated')",
    )
    .execute(&site.state.db)
    .await
    .unwrap();
    let key = site.key();
    assert_eq!(
        site.get(&key, "/files"),
        json!({ "files": [
            { "id": "f-a", "name": "Actors.json", "lines": 2 },
            { "id": "f-p", "name": "Map001.json", "lines": 4 },
        ] })
    );
    let numbers = |path: &str| -> (Value, Vec<(String, i64)>) {
        let found = site.get(&key, path);
        let lines = found["lines"].as_array().unwrap().iter();
        let lines = lines.map(|line| {
            let id = line["id"].as_str().unwrap().to_string();
            (id, line["number"].as_i64().unwrap())
        });
        (found["total"].clone(), lines.collect())
    };
    let dog = "%E7%8A%AC";
    for (path, total, lines) in [
        (
            "/segments",
            6,
            &[
                ("a1", 1),
                ("a2", 2),
                ("s1", 3),
                ("s2", 4),
                ("s3", 5),
                ("s4", 6),
            ][..],
        ),
        (
            "/segments?file=f-p&offset=1&limit=2",
            4,
            &[("s2", 4), ("s3", 5)],
        ),
        ("/segments?file=f-p&untranslated=true", 1, &[("s3", 5)]),
        (&format!("/segments?file=f-p&search={dog}"), 1, &[("s2", 4)]),
        ("/segments?ids=s4,a2", 2, &[("a2", 2), ("s4", 6)]),
        ("/segments?file=f-other", 0, &[]),
        // The errors first, as in the terminal.
        (
            "/check?filter=toCorrect",
            4,
            &[("a2", 2), ("s2", 4), ("a1", 1), ("s3", 5)],
        ),
        (
            "/check?filter=toCorrect&file=f-p",
            2,
            &[("s2", 4), ("s3", 5)],
        ),
        ("/check?filter=toCorrect&file=f-p&offset=1", 2, &[("s3", 5)]),
        (
            &format!("/check?filter=toCorrect&search={dog}"),
            2,
            &[("s2", 4), ("a1", 1)],
        ),
        (
            &format!("/check?filter=toCorrect&file=f-a&search={dog}"),
            1,
            &[("a1", 1)],
        ),
        ("/check?filter=pointedOut&file=f-a", 0, &[]),
    ] {
        let (found, shown) = numbers(path);
        let lines: Vec<_> = lines.iter().map(|(id, n)| (id.to_string(), *n)).collect();
        assert_eq!((found, shown), (json!(total), lines), "{path}");
    }
    // The number of the whole game, whatever the list shows (WB-D13).
    let check = site.get(&key, "/check?filter=toCorrect&file=f-a");
    assert_eq!(check["toCorrect"], 4);
    let reply = site.correct(&key, "s4", "Oiseau", "Moineau");
    assert_eq!(reply.json()["line"]["number"], 6);
}

#[tokio::test]
async fn a_page_follows_a_line_that_has_left_the_list() {
    // Two errors last in the game, and first in the lines to correct.
    let site = Site::with(&[
        ("n1", "猫", "", "untranslated"),
        ("n2", "犬", "", "untranslated"),
        ("n3", "鳥", "", "untranslated"),
        ("n4", "魚", "", "untranslated"),
        ("n5", "馬", "", "untranslated"),
        ("e1", "\\C[1]剣", "Epee", "translated"),
        ("e2", "\\C[1]盾", "Bouclier", "translated"),
    ])
    .await;
    let key = site.key();
    let page = |path: &str| -> (u64, u64, Vec<String>) {
        let found = site.get(&key, path);
        let lines = found["lines"].as_array().unwrap().iter();
        let ids = lines.map(|line| line["id"].as_str().unwrap().to_string());
        let number = |name: &str| found[name].as_u64().unwrap();
        (number("offset"), number("total"), ids.collect())
    };
    let found = |offset, total, ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        (offset, total, ids)
    };
    let left = "/segments?untranslated=true&limit=2";
    assert_eq!(page(left), found(0, 5, &["n1", "n2"]));
    assert_eq!(site.correct(&key, "n1", "", "Chat").status, 200);
    assert_eq!(site.correct(&key, "n2", "", "Chien").status, 200);
    for (place, expected) in [
        ("after&line=n2", found(0, 3, &["n3", "n4"])),
        ("after&line=n3", found(1, 3, &["n4", "n5"])),
        ("from&line=n4", found(1, 3, &["n4", "n5"])),
        ("before&line=n5", found(0, 3, &["n3", "n4"])),
        ("before&line=n4", found(0, 3, &["n3", "n4"])),
        ("around&line=n5", found(2, 3, &["n5"])),
        ("after&line=n5", found(3, 3, &[])),
        ("after&line=unknown", found(0, 3, &["n3", "n4"])),
    ] {
        assert_eq!(page(&format!("{left}&place={place}")), expected, "{place}");
    }
    // The same among the lines to correct, after a new check.
    let left = "/check?filter=toCorrect&limit=2";
    assert_eq!(page(left), found(0, 5, &["e1", "e2"]));
    assert_eq!(site.correct(&key, "e1", "Epee", "\\C[1]Épée").status, 200);
    for (place, expected) in [
        ("after&line=e1", found(0, 4, &["e2", "n3"])),
        ("after&line=e2", found(1, 4, &["n3", "n4"])),
        (
            "from&line=n4&lineUntranslated=true",
            found(2, 4, &["n4", "n5"]),
        ),
        (
            "after&line=n2&lineUntranslated=true",
            found(1, 4, &["n3", "n4"]),
        ),
        (
            "before&line=n4&lineUntranslated=true",
            found(0, 4, &["e2", "n3"]),
        ),
        (
            "around&line=n5&lineUntranslated=true",
            found(2, 4, &["n4", "n5"]),
        ),
    ] {
        assert_eq!(page(&format!("{left}&place={place}")), expected, "{place}");
    }
}

#[tokio::test]
async fn the_lines_per_page_are_kept_for_every_game() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    assert_eq!(site.get(&key, "/status")["linesPerPage"], 50);
    let choose = |lines: Value| {
        let body = Some(json!({ "linesPerPage": lines }));
        site.send(&key, "PUT /api/lines-per-page", body)
    };
    assert_eq!(choose(json!(200)).status, 200);
    for wrong in [json!(0), json!(75), json!(20_000), json!("50")] {
        assert_eq!(choose(wrong).code(), "invalid_input");
    }
    let other = site.send(&key, "GET /api/projects/other/status", None);
    assert_eq!(other.json()["linesPerPage"], 200);
    // In the data folder: the next program finds it, on another port.
    let kept = super::lines_per_page::read(&site.state.data_dir);
    assert_eq!(usize::from(kept), 200);
}

#[tokio::test]
async fn a_run_keeps_the_lines_it_is_going_to_translate() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    assert_eq!(site.get(&key, "/status")["busy"], false);
    let run = ProjectLock::acquire(&site.state.data_dir, "p")
        .await
        .unwrap();
    assert_eq!(site.get(&key, "/status")["busy"], true);
    let reply = site.correct(&key, "s3", "", "Chat");
    assert_eq!(
        (reply.status, reply.code().as_str()),
        (409, "segment_pending_in_run")
    );
    assert_eq!(site.correct(&key, "s1", "Epee", "Épée").status, 200);
    drop(run);
    assert_eq!(site.correct(&key, "s3", "", "Chat").status, 200);
}

/// By the app or another terminal: this server does not know about it.
#[tokio::test]
async fn an_export_started_elsewhere_keeps_every_line() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    assert_eq!(site.correct(&key, "s1", "Epee", "Épée").status, 200);
    let export = ProjectLock::for_export(&site.state.data_dir, "p")
        .await
        .unwrap();
    let undo = || site.send(&key, "POST /api/projects/p/segments/s1/undo", None);
    for reply in [site.correct(&key, "s1", "Épée", "Lame"), undo()] {
        assert_eq!(
            (reply.status, reply.code().as_str()),
            (409, "export_running")
        );
    }
    drop(export);
    // Refused, the correction can still be undone.
    assert_eq!(undo().status, 200);
}

#[tokio::test]
async fn the_status_names_the_waiting_game_and_the_last_line_read() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    let status = site.get(&key, "/status");
    assert!(status["waiting"].is_null() && status["position"].is_null());
    assert_eq!(status["stats"]["totalSegments"], 4);
    let waiting = site.link.wait_for(Waiting {
        project_id: "other".to_string(),
        title: "Autre".to_string(),
        screen: Screen::PointedOut,
    });
    let body = json!({ "segmentId": "s3" });
    let reply = site.send(&key, "PUT /api/projects/p/position", Some(body));
    assert_eq!(reply.status, 200);
    let status = site.get(&key, "/status");
    assert_eq!(
        status["waiting"],
        json!({ "projectId": "other", "title": "Autre", "screen": "pointedOut" })
    );
    assert_eq!(
        status["position"],
        json!({ "segmentId": "s3", "offset": 2 })
    );
    drop(waiting);
    assert!(site.get(&key, "/status")["waiting"].is_null());
}

#[tokio::test]
async fn a_refused_export_says_why_and_how_many() {
    let site = Site::with(&LINES).await;
    let key = site.key();
    let export = || {
        let reply = site.send(&key, "POST /api/projects/p/export", None);
        (reply.status, reply.json()["error"].clone())
    };
    assert!(site.get(&key, "/status")["export"].is_null());
    let (status, error) = export();
    assert_eq!(
        (status, &error["code"]),
        (409, &json!("export_untranslated"))
    );
    assert_eq!(error["details"]["untranslatedCount"], 1);
    // For a tab loaded again meanwhile.
    let kept = &site.get(&key, "/status")["export"];
    assert_eq!(
        *kept,
        json!({ "running": false, "answer": { "error": error } })
    );

    let run = ProjectLock::acquire(&site.state.data_dir, "p")
        .await
        .unwrap();
    let (status, error) = export();
    assert_eq!((status, &error["code"]), (409, &json!("project_busy")));
    drop(run);
    let other = site.send(&key, "POST /api/projects/Rin/export", None);
    assert_eq!(other.status, 404);
}

#[tokio::test]
async fn the_server_stops_with_its_owner() {
    let site = Site::with(&LINES).await;
    // A tab keeps its connection.
    let open = TcpStream::connect(("127.0.0.1", site.port)).unwrap();
    let (port, start) = (site.port, std::time::Instant::now());
    drop(site);
    assert!(start.elapsed().as_secs() < 6, "{:?}", start.elapsed());
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    drop(open);
}

const NAMED: [(&str, &str, &str, &str); 5] = [
    ("n1", "リンだ", "C'est Lynn", "translated"),
    ("n2", "魔法使いリンだ", "C'est Rin la mage", "translated"),
    ("n3", "アオイと剣", "Aoi et l'épée", "translated"),
    ("n4", "アオイだ", "C'est Aoi", "translated"),
    ("n5", "アオイ、リン", "", "untranslated"),
];

async fn site_with_names() -> Site {
    let site = Site::with(&NAMED).await;
    let name = "proper_noun";
    site.name("リン", "Lynn", name, &["n1", "n2"]).await;
    site.name("魔法使いリン", "Rin la mage", name, &["n2"])
        .await;
    site.name("アオイ", "Aoi", name, &["n3", "n4", "n5"]).await;
    site.name("剣", "", "noun", &["n3"]).await;
    site
}

fn sources(answer: &Value, list: &str) -> Vec<String> {
    let terms = answer[list].as_array().unwrap().iter();
    let source = |term: &Value| term["source"].as_str().unwrap().to_string();
    terms.map(source).collect()
}

#[tokio::test]
async fn the_names_are_the_short_list_of_the_terminal() {
    let site = site_with_names().await;
    let key = site.key();
    let all = site.get(&key, "/terms");
    assert_eq!(sources(&all, "terms"), ["アオイ", "リン", "魔法使いリン"]);
    assert_eq!(
        (&all["terms"][0]["lines"], &all["terms"][0]["examples"][0]),
        (&json!(3), &json!("アオイと剣"))
    );
    assert_eq!(all["terms"][2]["linkedTo"], "リン");
    assert_eq!((&all["total"], &all["scanned"]), (&json!(3), &json!(false)));
    let pair = &all["contradictions"][0];
    assert_eq!(all["contradictory"], 1);
    assert_eq!(
        (&pair["inside"]["target"], &pair["name"]["target"]),
        (&json!("Lynn"), &json!("Rin la mage"))
    );

    let page = site.get(&key, "/terms?offset=1&limit=1");
    assert_eq!(sources(&page, "terms"), ["リン"]);
    assert_eq!(page["total"], 3);
    // Whoever searches wants the word, name or not, by either text.
    for (search, found) in [("剣", "剣"), ("lynn", "リン")] {
        let page = site.get(&key, &format!("/terms?search={search}"));
        assert_eq!(sources(&page, "terms"), [found]);
        assert_eq!(page["contradictory"], 0);
    }
}

#[tokio::test]
async fn the_lines_without_a_name_are_found_exactly() {
    let site = site_with_names().await;
    let key = site.key();
    sqlx::query(
        "UPDATE terminology_translations SET target_text = 'Rin' WHERE target_text = 'Lynn'",
    )
    .execute(&site.state.db)
    .await
    .unwrap();
    let found = site.get(&key, "/segments?term=t-リン");
    assert_eq!(
        (&found["total"], &found["lines"][0]["id"]),
        (&json!(1), &json!("n1"))
    );
    assert_eq!(site.get(&key, "/segments?term=t-アオイ")["total"], 0);
    assert_eq!(
        site.get(&key, "/segments?term=t-リン&search=mage")["total"],
        0
    );
}

impl Site {
    fn rename(&self, key: &str, id: &str, expected: Value, target: &str) -> Reply {
        let line = format!("PUT /api/projects/p/terms/{id}");
        let body = json!({ "target": target, "expected": expected });
        self.send(key, &line, Some(body))
    }

    fn remove(&self, key: &str, id: &str, expected: Value) -> Reply {
        let line = format!("DELETE /api/projects/p/terms/{id}");
        self.send(key, &line, Some(json!({ "expected": expected })))
    }

    fn add(&self, key: &str, source: &str, target: &str) -> Reply {
        let body = json!({ "source": source, "target": target });
        self.send(key, "POST /api/projects/p/terms", Some(body))
    }

    /// The name of the list written `source`.
    fn term(&self, key: &str, source: &str) -> Value {
        let list = self.get(key, "/terms");
        let mut terms = list["terms"].as_array().unwrap().iter();
        let term = terms.find(|term| term["source"] == source);
        term.cloned().unwrap_or(Value::Null)
    }
}

#[tokio::test]
async fn a_name_is_corrected_over_the_one_shown_only() {
    let site = site_with_names().await;
    let key = site.key();
    let term = site.rename(&key, "t-リン", json!("Lynn"), "Rin").json()["term"].clone();
    assert_eq!(
        (
            &term["target"],
            &term["linesToRedo"],
            &term["linesProtected"]
        ),
        (&json!("Rin"), &json!(1), &json!(0))
    );
    let list = site.get(&key, "/terms");
    assert_eq!(
        (&list["contradictory"], &list["linesToRedo"]),
        (&json!(0), &json!(1))
    );
    // Said until the terminal has asked, also after the page is loaded again.
    assert_eq!(site.term(&key, "リン")["linesToRedo"], 1);
    assert!(site.term(&key, "アオイ")["linesToRedo"].is_null());

    let reply = site.rename(&key, "t-リン", json!("Lynn"), "Rinne");
    assert_eq!((reply.status, reply.code().as_str()), (409, "term_changed"));
    assert_eq!(reply.json()["error"]["details"]["target"], "Rin");
    let reply = site.remove(&key, "t-リン", json!("Lynn"));
    assert_eq!(reply.code(), "term_changed");
    assert_eq!(site.term(&key, "リン")["target"], "Rin");

    // Put back as it was: nothing to ask for.
    assert_eq!(
        site.rename(&key, "t-リン", json!("Rin"), "Lynn").status,
        200
    );
    assert!(site.term(&key, "リン")["linesToRedo"].is_null());

    let blank = site.rename(&key, "t-リン", json!("Lynn"), "  ");
    assert_eq!((blank.status, blank.code().as_str()), (400, "invalid_term"));
    let unknown = site.rename(&key, "none", json!(null), "Rin");
    assert_eq!(
        (unknown.status, unknown.code().as_str()),
        (404, "unknown_term")
    );
    // What was shown is not an option.
    let line = "PUT /api/projects/p/terms/t-リン";
    let reply = site.send(&key, line, Some(json!({ "target": "Rin" })));
    assert_eq!(reply.status, 422);
}

#[tokio::test]
async fn a_name_is_corrected_for_one_game_and_removed_from_all() {
    let site = site_with_names().await;
    let key = site.key();
    let run = |sql: &'static str| sqlx::query(sql).execute(&site.state.db);
    // The same names in the other game, which shares the translation of one.
    run(
        "INSERT INTO segments (id, source_file_id, json_key, source_text) \
         VALUES ('o1', 'f-other', '/o1', 'アオイとリン')",
    )
    .await
    .unwrap();
    run(
        "INSERT INTO terminology_occurrences (entry_id, project_id, segment_id, surface_text, \
             engine_kind) SELECT id, 'other', 'o1', canonical_text, 'dialogue' \
         FROM terminology_entries WHERE canonical_text IN ('アオイ', 'リン')",
    )
    .await
    .unwrap();
    run("UPDATE terminology_translations SET project_id = NULL WHERE target_text = 'Aoi'")
        .await
        .unwrap();
    let other = || {
        let reply = site
            .send(&key, "GET /api/projects/other/terms", None)
            .json();
        let terms = reply["terms"].as_array().unwrap().clone();
        let read = |term: Value| format!("{} {}", term["source"], term["target"]);
        terms.into_iter().map(read).collect::<Vec<_>>()
    };
    let before = other();
    assert_eq!(
        site.rename(&key, "t-アオイ", json!("Aoi"), "Aoï").status,
        200
    );
    assert_eq!(site.term(&key, "アオイ")["target"], "Aoï");
    assert_eq!(other(), before);

    assert_eq!(site.remove(&key, "t-アオイ", json!("Aoï")).status, 200);
    assert!(site.term(&key, "アオイ").is_null());
    assert_eq!(other().len(), 1);
    let gone = site.rename(&key, "t-アオイ", json!("Aoï"), "Aoi");
    assert_eq!((gone.status, gone.code().as_str()), (409, "term_removed"));

    // Adding it again brings it back.
    let term = site.add(&key, "アオイ", "Aoy").json()["term"].clone();
    assert_eq!(
        (&term["id"], &term["lines"]),
        (&json!("t-アオイ"), &json!(3))
    );
    assert_eq!(other(), before);
}

#[tokio::test]
async fn a_name_already_there_is_not_written_over_by_an_addition() {
    let site = site_with_names().await;
    let key = site.key();
    let reply = site.add(&key, "リン", "Rinne");
    assert_eq!((reply.status, reply.code().as_str()), (409, "term_known"));
    assert!(reply.body.contains("リン → Lynn"), "{}", reply.body);
    assert_eq!(site.term(&key, "リン")["target"], "Lynn");
    // A word left out of the list, without a translation, may get one.
    let term = site.add(&key, "剣", "épée").json()["term"].clone();
    assert_eq!(
        (&term["id"], &term["linesToRedo"]),
        (&json!("t-剣"), &json!(0))
    );
    assert_eq!(site.term(&key, "剣")["target"], "épée");
    let absent = site.add(&key, "猫村", "Village-Chat").json()["term"].clone();
    assert_eq!(absent["lines"], 0);
    let sentence = site.add(&key, "アオイは剣を持っている。リンも。", "x");
    assert_eq!(
        (sentence.status, sentence.code().as_str()),
        (400, "invalid_term")
    );
}

#[tokio::test]
async fn no_name_is_written_during_a_run() {
    let site = site_with_names().await;
    let key = site.key();
    let run = ProjectLock::acquire(&site.state.data_dir, "p")
        .await
        .unwrap();
    for reply in [
        site.rename(&key, "t-リン", json!("Lynn"), "Rin"),
        site.remove(&key, "t-リン", json!("Lynn")),
        site.add(&key, "剣", "épée"),
    ] {
        assert_eq!((reply.status, reply.code().as_str()), (409, "project_busy"));
    }
    assert_eq!(site.term(&key, "リン")["target"], "Lynn");
    drop(run);
    assert_eq!(
        site.rename(&key, "t-リン", json!("Lynn"), "Rin").status,
        200
    );
}

/// The lines a person wrote are counted apart, as in the terminal.
#[tokio::test]
async fn a_line_corrected_by_hand_is_not_among_the_lines_to_do_again() {
    let site = site_with_names().await;
    let key = site.key();
    assert_eq!(
        site.correct(&key, "n1", "C'est Lynn", "C'est Lynn !")
            .status,
        200
    );
    let term = site.rename(&key, "t-リン", json!("Lynn"), "Rin").json()["term"].clone();
    assert_eq!(
        (&term["linesToRedo"], &term["linesProtected"]),
        (&json!(0), &json!(1))
    );
    assert_eq!(site.get(&key, "/segments?term=t-リン")["total"], 0);
}
