//! CL-5: `segments`, `set`, `options`.

use serde_json::{json, Value};

use hoshi2star_lib::core::project_lock::ProjectLock;

use crate::server::MockServer;
use crate::world::{block_on, World};

/// A game fully translated by the simulated server.
fn translated(world: &World, fixture: &str) -> (MockServer, String) {
    let server = MockServer::start();
    let id = world.open(&world.game(fixture));
    world.use_server(&server);
    world.data(&["translate", &id]);
    (server, id)
}

fn set(world: &World, id: &str, edits: &Value) -> crate::world::Run {
    world.run_with_input(&["--json", "set", id], &edits.to_string())
}

fn targets(world: &World) -> Vec<String> {
    world.query("SELECT target_text FROM segments ORDER BY id")
}

#[test]
fn critical_segment_can_be_fixed_then_exported() {
    let world = World::new();
    let (_server, id) = translated(&world, "mv");
    world
        .execute(r"UPDATE segments SET target_text = 'Or perdu.' WHERE source_text LIKE '%\V[1]%'");
    assert_eq!(world.run_json(&["export", &id]).code, 4);

    let critical = world.data(&["segments", &id, "--critical"]);
    assert_eq!(critical["total"], 1, "{critical}");
    let line = &critical["segments"][0];
    assert_eq!(line["target"], "Or perdu.");
    assert_eq!(line["errors"][0]["type"], "missing_placeholder");
    assert_eq!(line["errors"][0]["critical"], true);

    // A correction that is still wrong is saved, and says so.
    let line_id = line["id"].clone();
    let run = set(
        &world,
        &id,
        &json!([{ "id": line_id, "target": "Il a de l'or." }]),
    );
    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["segments"][0]["critical"], true);

    let run = set(
        &world,
        &id,
        &json!([{ "id": line_id, "target": r"Tu as \V[1] or." }]),
    );
    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["segments"][0]["critical"], false);
    assert_eq!(world.data(&["segments", &id, "--critical"])["total"], 0);
    assert_eq!(world.run_json(&["export", &id]).code, 0);
}

#[test]
fn set_keeps_escape_codes_and_newlines() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    let line = world.data(&["segments", &id, "--limit", "1"])["segments"][0].clone();
    let target = "\\C[1]« L'épée »\\C[0]\nn'est \"plus\" là \\\\ %1 $HOME `x`";

    let run = set(
        &world,
        &id,
        &json!([{ "id": line["id"], "target": target }]),
    );

    assert_eq!(run.code, 0, "{run:#?}");
    let stored = world.query("SELECT target_text FROM segments WHERE status = 'translated'");
    assert_eq!(stored, [target]);
}

#[test]
fn set_refuses_a_segment_of_another_project() {
    let world = World::new();
    let mine = world.open(&world.game_named("mv", "a"));
    let other = world.open(&world.game_named("mv", "b"));
    let first =
        |id: &str| world.data(&["segments", id, "--limit", "1"])["segments"][0]["id"].clone();
    let before = targets(&world);

    let edits = json!([
        { "id": first(&mine), "target": "Bon" },
        { "id": first(&other), "target": "Intrus" },
    ]);
    let run = set(&world, &mine, &edits);

    assert_eq!(run.code, 2, "{run:#?}");
    assert_eq!(run.error_code(), "unknown_segment");
    assert_eq!(
        run.json()["error"]["details"]["ids"],
        json!([first(&other)])
    );
    assert_eq!(targets(&world), before, "nothing is written");
}

#[test]
fn set_is_all_or_nothing_on_invalid_input() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    let lines = world.data(&["segments", &id, "--limit", "2"]);
    let (a, b) = (&lines["segments"][0]["id"], &lines["segments"][1]["id"]);
    let before = targets(&world);

    for (input, code) in [
        (
            json!([{ "id": a, "target": "Bon" }, { "id": b }]).to_string(),
            "invalid_input",
        ),
        (
            json!([{ "id": a, "target": "Bon" }, { "id": b, "target": 3 }]).to_string(),
            "invalid_input",
        ),
        (
            json!([{ "id": a, "target": "Bon", "statut": "x" }]).to_string(),
            "invalid_input",
        ),
        (
            json!({ "id": a, "target": "Bon" }).to_string(),
            "invalid_input",
        ),
        (
            json!([{ "id": a, "target": "Bon" }, { "id": a, "target": "Mieux" }]).to_string(),
            "duplicate_segment",
        ),
        (
            json!([{ "id": a, "target": "Bon" }, { "id": "absent", "target": "x" }]).to_string(),
            "unknown_segment",
        ),
        ("[]".to_string(), "invalid_input"),
        ("pas du json".to_string(), "invalid_input"),
        (String::new(), "invalid_input"),
    ] {
        let run = world.run_with_input(&["--json", "set", &id], &input);
        assert_eq!(run.code, 2, "{input}: {run:#?}");
        assert_eq!(run.error_code(), code, "{input}");
        assert_eq!(targets(&world), before, "{input}");
    }
}

/// CL-D9: while a run holds the project, only lines it is done with change.
#[test]
fn set_during_a_run_refuses_the_pending_lines() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mv"));
    world.use_server(&server);
    world.data(&["translate", &id, "--limit", "1"]);
    let line = |status: &str| {
        world.data(&["segments", &id, "--status", status, "--limit", "1"])["segments"][0]["id"]
            .clone()
    };
    let (done, pending) = (line("translated"), line("untranslated"));
    let _run = block_on(ProjectLock::acquire(&world.data_dir(), &id)).unwrap();
    let before = targets(&world);

    let both = json!([{ "id": done, "target": "Bon" }, { "id": pending, "target": "Trop tôt" }]);
    let refused = set(&world, &id, &both);
    assert_eq!(refused.code, 6, "{refused:#?}");
    assert_eq!(refused.error_code(), "segment_pending_in_run");
    assert_eq!(targets(&world), before);

    let allowed = set(&world, &id, &json!([{ "id": done, "target": "Bon" }]));
    assert_eq!(allowed.code, 0, "{allowed:#?}");

    // An export has already checked the translated lines: none changes.
    let _export = block_on(ProjectLock::for_export(&world.data_dir(), &id)).unwrap();
    let before = targets(&world);
    let refused = set(&world, &id, &json!([{ "id": done, "target": "Mieux" }]));
    assert_eq!(
        (refused.code, refused.error_code().as_str()),
        (6, "export_running")
    );
    assert_eq!(targets(&world), before);
}

#[test]
fn segments_filters_and_pages() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    let all = world.data(&["segments", &id]);
    let total = all["total"].as_u64().unwrap();
    assert_eq!(total, 32);

    let page = world.run_json(&["segments", &id, "--limit", "10", "--offset", "30"]);
    assert_eq!(page.json()["data"]["segments"].as_array().unwrap().len(), 2);
    let first = world.run_json(&["segments", &id, "--limit", "10"]);
    assert!(first.json()["next"][0]
        .as_str()
        .unwrap()
        .contains("--offset 10"));

    let found = world.data(&["segments", &id, "--search", r"\V[1]"]);
    assert_eq!(found["total"], 1, "{found}");
    // `%` and `_` are ordinary characters.
    assert_eq!(world.data(&["segments", &id, "--search", "_"])["total"], 0);
    assert_eq!(
        world.data(&["segments", &id, "--status", "reviewed"])["total"],
        0
    );
}

#[test]
fn text_fit_can_be_enabled() {
    let world = World::new();
    let id = world.open(&world.game("mz_fit"));
    let before = world.data(&["options", &id]);
    assert_eq!(before["textFit"]["supported"], true, "{before}");
    assert_eq!(before["textFit"]["enabled"], false);

    let on = world.data(&["options", &id, "--text-fit", "on"]);
    assert_eq!(on["textFit"]["enabled"], true);
    assert_eq!(on["textFit"]["settings"]["enabledDialogue"], true);
    assert_eq!(on["textFit"]["settings"]["enabledDescriptions"], true);
    assert_eq!(world.data(&["options", &id])["textFit"]["enabled"], true);

    let off = world.data(&["options", &id, "--text-fit", "off"]);
    assert_eq!(off["textFit"]["enabled"], false);

    // MV has no measurable message window: refused, with the reason.
    let mv = world.open(&world.game("mv"));
    let refused = world.run_json(&["options", &mv, "--text-fit", "on"]);
    assert_eq!(refused.code, 1, "{refused:#?}");
    assert_eq!(refused.error_code(), "text_fit_unsupported");
}

#[test]
fn categories_can_be_enabled_and_disabled() {
    let world = World::new();
    let id = world.open(&world.game("mz_coverage"));
    let options = world.data(&["options", &id]);
    let category = |state: &str| {
        options["categories"]
            .as_array()
            .unwrap()
            .iter()
            .find(|category| category["state"] == state && category["segmentCount"] != json!(0))
            .unwrap_or_else(|| panic!("no {state} category: {options}"))["key"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (verified, blocked) = (category("verified"), category("blocked"));
    let lines = || {
        world.data(&["status", &id])["stats"]["totalSegments"]
            .as_u64()
            .unwrap()
    };
    let before = lines();

    for (args, code) in [
        (&["--enable", "absente"][..], "unknown_category"),
        (&["--enable", &blocked][..], "category_blocked"),
        (
            &["--enable", &verified, "--disable", &verified][..],
            "invalid_arguments",
        ),
    ] {
        let run = world.run_json(&[&["options", id.as_str()], args].concat());
        assert_eq!(run.code, 2, "{args:?}: {run:#?}");
        assert_eq!(run.error_code(), code, "{args:?}");
        assert_eq!(lines(), before, "{args:?}");
    }

    world.data(&["options", &id, "--enable", &verified]);
    assert!(lines() > before);
    world.data(&["options", &id, "--disable", &verified]);
    assert_eq!(lines(), before);
}

#[test]
fn open_reports_disabled_options() {
    let world = World::new();
    let game = world.game("mz_coverage");
    let run = world.run_json(&["open", game.to_str().unwrap()]);
    let options = run.json()["data"]["options"].clone();
    assert!(
        !options["disabledCategories"].as_array().unwrap().is_empty(),
        "{options}"
    );
    assert!(run.json()["warnings"]
        .to_string()
        .contains("options_disabled"));
    let id = run.json()["data"]["project"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        world.data(&["status", &id])["options"]["disabledCategories"],
        options["disabledCategories"]
    );

    let fit = world.data(&["open", world.game("mz_fit").to_str().unwrap()]);
    assert_eq!(fit["options"]["textFitAvailable"], true);
    // Nothing is turned on without being asked for.
    assert_eq!(fit["options"]["textFitEnabled"], false);
}

#[test]
fn export_warns_when_text_fit_is_off() {
    let world = World::new();
    let (_server, id) = translated(&world, "mz_fit");
    let run = world.run_json(&["export", &id]);
    assert_eq!(run.code, 0, "{run:#?}");
    assert!(run.json()["warnings"]
        .to_string()
        .contains("text_fit_disabled"));
    world.data(&["options", &id, "--text-fit", "on"]);
    let run = world.run_json(&["export", &id]);
    assert_eq!(run.code, 0, "{run:#?}");
    assert!(!run.json()["warnings"]
        .to_string()
        .contains("text_fit_disabled"));
}
