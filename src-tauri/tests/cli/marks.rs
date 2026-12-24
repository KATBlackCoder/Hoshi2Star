//! Plan MI: a technical mark `⟦ph_…⟧` invented by the model never reaches the
//! game (first real run of the terminal, 2026-12-24).

use serde_json::json;

use crate::server::MockServer;
use crate::world::World;

const SOURCE: &str = "セーブしますか？";

fn opened() -> (World, MockServer, String) {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mz"));
    world.use_server(&server);
    (world, server, id)
}

fn line(world: &World) -> (String, String) {
    let one = |column: &str| {
        world
            .query(&format!(
                "SELECT COALESCE({column}, '') FROM segments WHERE source_text = '{SOURCE}'"
            ))
            .remove(0)
    };
    (one("target_text"), one("status"))
}

#[test]
fn an_invented_mark_is_asked_again() {
    let (world, server, id) = opened();
    server.answer_once(SOURCE, "Save? ⟦ph_N⟧");
    server.answer(SOURCE, "Save?");

    let run = world.run_json(&["translate", &id]);

    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["summary"]["failed"], 0);
    assert_eq!(line(&world), ("Save?".into(), "translated".into()));
    assert_eq!(world.data(&["qa", &id])["report"]["criticalCount"], 0);
    assert_eq!(world.run_json(&["export", &id]).code, 0);
}

#[test]
fn a_mark_in_every_answer_leaves_the_line_untranslated() {
    let (world, server, id) = opened();
    server.answer(SOURCE, "Save? ⟦ph_N⟧");

    let run = world.run_json(&["translate", &id]);

    assert_eq!(run.code, 3, "{run:#?}");
    assert_eq!(run.json()["data"]["summary"]["failed"], 1);
    assert_eq!(line(&world), (String::new(), "untranslated".into()));
    let export = world.run_json(&["export", &id]);
    assert_eq!(export.code, 4, "{export:#?}");
    assert_eq!(export.error_code(), "export_untranslated");
}

#[test]
fn a_mark_already_saved_with_score_100_blocks_the_export() {
    let (world, _server, id) = opened();
    world.data(&["translate", &id]);
    // What the versions before plan MI wrote.
    world.execute(&format!(
        "UPDATE segments SET target_text = 'Save? ⟦ph_N⟧', status = 'translated', \
         qa_score = 100 WHERE source_text = '{SOURCE}'"
    ));

    let qa = world.data(&["qa", &id]);
    assert_eq!(qa["report"]["criticalCount"], 1, "{qa}");
    assert_eq!(qa["report"]["errorsByType"]["unknown_placeholder"], 1);
    let export = world.run_json(&["export", &id]);
    assert_eq!(export.code, 4, "{export:#?}");
    assert_eq!(export.error_code(), "export_critical_qa");

    let critical = world.data(&["segments", &id, "--critical"]);
    let error = &critical["segments"][0]["errors"][0];
    assert_eq!(error["type"], "unknown_placeholder");
    assert!(error["message"].as_str().unwrap().contains("⟦ph_N⟧"));

    // `set` still says so, and a clean text frees the export.
    let set = |target: &str| {
        let edits = json!([{ "id": critical["segments"][0]["id"], "target": target }]);
        let run = world.run_with_input(&["--json", "set", &id], &edits.to_string());
        assert_eq!(run.code, 0, "{run:#?}");
        run.json()["data"]["segments"][0]["critical"].clone()
    };
    assert_eq!(set("Save the game? ⟦ph_7⟧"), true);
    assert_eq!(set("Save?"), false);
    assert_eq!(
        world.query("SELECT target_text FROM tm_entries"),
        ["Save?"],
        "the marked text stays out of the memory"
    );
    assert_eq!(world.run_json(&["export", &id]).code, 0);
}
