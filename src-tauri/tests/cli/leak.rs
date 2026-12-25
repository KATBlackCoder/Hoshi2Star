//! Plan CU: an answer that holds the text of the next line is not saved.

use serde_json::Value;

use crate::server::MockServer;
use crate::world::World;

const WELCOME: &str = "ようこそ、旅人よ！";
/// The next line, as the server and the game see it.
const GOLD_SENT: &str = "所持金は⟦ph_0⟧ゴールドです。";
const GOLD: &str = "Your gold is \\V[1] pieces.";
const LEAKED: &str = "Welcome, traveler! Your gold is \\V[1] pieces.";

/// A game translated by a model that repeats the next line, `times` times.
fn translated(times: Option<usize>) -> (World, MockServer, String, i32) {
    let world = World::new();
    let server = MockServer::start();
    world.use_server(&server);
    let id = world.open(&world.game("mz"));
    server.answer(GOLD_SENT, "Your gold is ⟦ph_0⟧ pieces.");
    if times == Some(1) {
        server.answer(WELCOME, "Welcome, traveler!");
        server.answer_once(WELCOME, LEAKED);
    } else {
        server.answer(WELCOME, LEAKED);
    }
    let run = world.run_json(&["translate", &id]);
    (world, server, id, run.code)
}

fn line(world: &World, source: &str) -> Value {
    let found = world.query(&format!(
        "SELECT target_text || '|' || status || '|' || COALESCE(qa_score, '-') \
         FROM segments WHERE source_text LIKE '{source}%'"
    ));
    assert_eq!(found.len(), 1);
    Value::from(found[0].clone())
}

#[test]
fn the_line_is_asked_again_alone() {
    let (world, server, id, code) = translated(Some(1));
    assert_eq!(code, 0);
    assert_eq!(line(&world, WELCOME), "Welcome, traveler!|translated|100");
    assert_eq!(line(&world, "所持金は"), format!("{GOLD}|translated|100"));

    let calls = server.calls();
    let asked: Vec<_> = calls
        .iter()
        .filter(|call| call.texts.iter().any(|text| text == WELCOME))
        .collect();
    assert_eq!(asked.len(), 2);
    assert!(asked[0].user.contains("所持金は"));
    assert_eq!(asked[1].texts, [WELCOME]);
    assert!(!asked[1].user.contains("所持金は"), "{}", asked[1].user);
    let sent: usize = calls.iter().map(|call| call.texts.len()).sum();
    let lines = world.data(&["status", &id])["stats"]["totalSegments"].clone();
    assert!(sent as u64 <= lines.as_u64().unwrap() + 1);
    world.data(&["export", &id]);
}

#[test]
fn without_a_better_answer_the_export_is_refused() {
    let (world, server, id, code) = translated(None);
    assert_eq!(code, 3);
    assert_eq!(line(&world, WELCOME), "|untranslated|-");
    assert_eq!(line(&world, "所持金は"), format!("{GOLD}|translated|100"));
    let asked = server.calls();
    let asked = asked
        .iter()
        .filter(|call| call.texts.contains(&WELCOME.to_string()));
    assert_eq!(asked.count(), 3);

    let qa = world.data(&["qa", &id]);
    assert_eq!(qa["report"]["criticalCount"], 0);
    assert_eq!(qa["untranslatedCount"], 1);
    let export = world.run_json(&["export", &id]);
    assert_eq!(
        (export.code, export.error_code().as_str()),
        (4, "export_untranslated")
    );

    // Written by hand, the copied text is still refused.
    let segments = world.data(&["segments", &id, "--status", "untranslated"]);
    let line = segments["segments"][0]["id"].as_str().unwrap();
    let edit = format!(r#"[{{"id": "{line}", "target": {}}}]"#, Value::from(LEAKED));
    world.run_with_input(&["set", &id], &edit);
    let export = world.run_json(&["export", &id]);
    assert_eq!(export.error_code(), "export_critical_qa");
}
