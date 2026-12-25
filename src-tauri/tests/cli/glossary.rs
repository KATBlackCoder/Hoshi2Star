//! CL-6: `glossary`.

use serde_json::{json, Value};

use crate::server::MockServer;
use crate::wolf::packed_game;
use crate::world::World;

fn scanned(world: &World, fixture: &str) -> (MockServer, String) {
    let server = MockServer::start();
    let id = world.open(&world.game(fixture));
    world.use_server(&server);
    world.data(&["glossary", "scan", &id]);
    (server, id)
}

fn terms(world: &World, id: &str, options: &[&str]) -> Vec<Value> {
    let args = [&["glossary", "list", id, "--limit", "500"], options].concat();
    world.data(&args)["terms"].as_array().unwrap().clone()
}

fn term(world: &World, id: &str, source: &str) -> Value {
    terms(world, id, &["--all"])
        .into_iter()
        .find(|term| term["source"] == source)
        .unwrap_or_else(|| panic!("{source} is not in the glossary"))
}

/// Requests whose instructions carry `source=target`, and all the others.
fn told(server: &MockServer, source: &str, target: &str) -> (Vec<String>, Vec<String>) {
    let hint = format!("{source}={target}");
    let (with, without): (Vec<_>, Vec<_>) = server
        .calls()
        .into_iter()
        .partition(|call| call.system.contains(&hint));
    let texts = |calls: Vec<crate::server::Call>| calls.into_iter().flat_map(|c| c.texts).collect();
    (texts(with), texts(without))
}

#[test]
fn glossary_scan_finds_the_speakers() {
    let world = World::new();
    let (_server, id) = scanned(&world, "mz");

    let names = terms(&world, &id, &[]);
    let speaker = names.iter().find(|term| term["source"] == "案内人");
    let speaker = speaker.unwrap_or_else(|| panic!("no speaker: {names:#?}"));
    assert_eq!(speaker["target"], Value::Null);
    assert!(speaker["count"].as_i64().unwrap() > 0);
    // Ordinary vocabulary is left out unless asked for.
    assert!(names
        .iter()
        .all(|term| term["type"] != "general" || term["partOfSpeech"] == "proper_noun"));
    assert!(terms(&world, &id, &["--all"]).len() > names.len());
}

#[test]
fn a_wolf_scan_finds_the_speakers() {
    let world = World::new();
    let game = packed_game(&world, "\\E村人\nこんにちは、旅の人");
    let opened = world.data(&["open", game.to_str().unwrap(), "--unpack"]);
    let id = opened["project"]["id"].as_str().unwrap();
    world.data(&["glossary", "scan", id]);
    assert_eq!(term(&world, id, "村人")["type"], "speaker");
}

#[test]
fn added_term_reaches_the_prompt() {
    for scan_first in [false, true] {
        let world = World::new();
        let server = MockServer::start();
        let id = world.open(&world.game("mz"));
        world.use_server(&server);
        if scan_first {
            world.data(&["glossary", "scan", &id]);
        }
        // A word the analyser does not know as one term.
        let added = world.data(&["glossary", "add", &id, "空から星", "étoile du ciel"]);
        assert_eq!(added["term"]["target"], "étoile du ciel");
        assert!(added["term"]["count"].as_i64().unwrap() > 0, "{added}");
        // It is kept by the next scan.
        world.data(&["glossary", "scan", &id]);

        world.run_json(&["translate", &id]);

        let (with, without) = told(&server, "空から星", "étoile du ciel");
        assert!(
            with.iter().any(|text| text.contains("空から星")),
            "{with:?}"
        );
        assert!(!without.iter().any(|text| text.contains("空から星")));
    }
}

#[test]
fn a_term_the_scan_found_can_be_added_and_edited() {
    let world = World::new();
    let (_server, id) = scanned(&world, "mz");
    let before = term(&world, &id, "案内人");

    let added = world.data(&["glossary", "add", &id, "案内人", "Guide"]);
    assert_eq!(added["term"]["id"], before["id"], "no second entry");
    assert_eq!(added["term"]["target"], "Guide");

    let edited = world.data(&[
        "glossary",
        "edit",
        &id,
        "案内人",
        "--target",
        "Éclaireur",
        "--type",
        "character",
    ]);
    assert_eq!(edited["term"]["target"], "Éclaireur");
    assert_eq!(edited["term"]["type"], "character");
    assert_eq!(term(&world, &id, "案内人")["target"], "Éclaireur");

    let nothing = world.run_json(&["glossary", "edit", &id, "案内人"]);
    assert_eq!(nothing.code, 2, "{nothing:#?}");
    let unknown = world.run_json(&["glossary", "edit", &id, "無い", "--target", "x"]);
    assert_eq!(unknown.code, 2, "{unknown:#?}");
    assert_eq!(unknown.error_code(), "unknown_term");
}

#[test]
fn archived_term_is_ignored() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    world.data(&["glossary", "add", &id, "旅人", "voyageur"]);
    world.data(&["glossary", "archive", &id, "旅人"]);

    assert!(!terms(&world, &id, &["--all"])
        .iter()
        .any(|term| term["source"] == "旅人"));
    world.run_json(&["translate", &id]);
    assert!(told(&server, "旅人", "voyageur").0.is_empty());

    // Adding it again brings it back.
    world.data(&["glossary", "add", &id, "旅人", "voyageur"]);
    assert_eq!(term(&world, &id, "旅人")["target"], "voyageur");
}

#[test]
fn a_term_stays_in_its_project_unless_asked() {
    let world = World::new();
    let first = world.open(&world.game_named("mz", "a"));
    let second = world.open(&world.game_named("mz", "b"));
    world.data(&["glossary", "scan", &second]);
    world.data(&["glossary", "add", &first, "案内人", "Guide"]);
    assert_eq!(term(&world, &second, "案内人")["target"], Value::Null);
    world.data(&["glossary", "add", &first, "案内人", "Guide", "--global"]);
    assert_eq!(term(&world, &second, "案内人")["target"], "Guide");
}

#[test]
fn glossary_translate_only_does_the_names_left() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    world.data(&["glossary", "add", &id, "案内人", "Guide"]);
    let names = terms(&world, &id, &["--untranslated"]).len();
    assert!(names > 1);

    let run = world.run_json(&["glossary", "translate", &id]);
    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["translated"], names);
    // The names must be read before the game is translated.
    let next = run.json()["next"].to_string();
    assert!(next.contains("glossary list"), "{next}");
    let asked: Vec<String> = server.calls().into_iter().flat_map(|c| c.texts).collect();
    assert_eq!(asked.len(), names);
    assert!(!asked.contains(&"案内人".to_string()));
    assert_eq!(term(&world, &id, "案内人")["target"], "Guide");

    let again = world.data(&["glossary", "translate", &id]);
    assert_eq!(again["translated"], 0);
    let all = world.data(&["glossary", "translate", &id, "--all"]);
    assert!(all["translated"].as_i64().unwrap() > 0);
}

/// One unusable answer loses its terms only: the others are saved.
#[test]
fn an_unusable_answer_does_not_lose_the_other_terms() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    // Copied from the source: refused by the engine.
    server.answer("案内人", "案内人");
    let names = terms(&world, &id, &[]).len();

    let run = world.run_json(&["glossary", "translate", &id, "--profile", "eco"]);

    assert_eq!(run.code, 3, "{run:#?}");
    let data = run.json()["data"].clone();
    assert_eq!(data["failed"], 1, "{data}");
    assert_eq!(data["translated"], names - 1);
}

#[test]
fn glossary_translate_without_a_server_exits_5() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    server.fail_when(|_| Some(503));
    let run = world.run_json(&["glossary", "translate", &id]);
    assert_eq!(run.code, 5, "{run:#?}");
}

#[test]
fn translate_warns_when_the_glossary_was_never_scanned() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mz"));
    world.use_server(&server);
    let warned = |run: crate::world::Run| {
        run.json()["warnings"]
            .to_string()
            .contains("glossary_never_scanned")
    };
    // A warning only: the run is done.
    let run = world.run_json(&["translate", &id, "--limit", "1"]);
    assert_eq!(run.json()["data"]["summary"]["count"], json!(1));
    assert!(run.stderr.contains("glossary scan"), "{run:#?}");
    assert!(warned(run));

    world.data(&["glossary", "scan", &id]);
    assert!(!warned(world.run_json(&["translate", &id, "--limit", "1"])));
}

// ── HTTP 524: a gateway cuts the requests that take too long ─────────────────

/// Number of terms of each request to the model.
fn request_sizes(server: &MockServer) -> Vec<usize> {
    server.calls().iter().map(|call| call.texts.len()).collect()
}

#[test]
fn glossary_translate_splits_the_requests_cut_by_a_gateway() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    let names = terms(&world, &id, &[]).len();
    assert!(names > 8, "{names}");
    server.fail_when(|call| (call.texts.len() > 2).then_some(524));

    let run = world.run_json(&["glossary", "translate", &id]);

    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["translated"], names);
    let sizes = request_sizes(&server);
    // Never the same request twice, and the size that works is kept.
    assert_eq!(sizes[..2], [names, names / 2], "{sizes:?}");
    let works = sizes.iter().position(|size| *size <= 2).unwrap();
    assert!(sizes[works..].iter().all(|size| *size <= 2), "{sizes:?}");
}

#[test]
fn a_term_that_times_out_does_not_stop_the_others() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    let names = terms(&world, &id, &[]).len();
    server.fail_when(|call| {
        let slow = call.texts.iter().any(|text| text == "案内人");
        slow.then_some(524)
    });

    let run = world.run_json(&["glossary", "translate", &id]);

    assert_eq!(run.code, 3, "{run:#?}");
    let data = run.json()["data"].clone();
    assert_eq!(data["failed"], 1, "{data}");
    assert_eq!(data["translated"], names - 1);
    assert_eq!(terms(&world, &id, &["--untranslated"]).len(), 1);
}

#[test]
fn repeated_timeouts_of_single_terms_stop_and_keep_what_is_saved() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    let first_done = std::sync::atomic::AtomicBool::new(false);
    server.fail_when(move |_| {
        let down = first_done.swap(true, std::sync::atomic::Ordering::SeqCst);
        down.then_some(524)
    });

    let run = world.run_json(&["glossary", "translate", &id, "--batch-size", "1"]);

    assert_eq!(run.code, 5, "{run:#?}");
    assert_eq!(request_sizes(&server), [1, 1, 1, 1]);
    let left = terms(&world, &id, &["--untranslated"]).len();
    assert_eq!(left, terms(&world, &id, &[]).len() - 1);
}

#[test]
fn the_batch_size_of_the_settings_bounds_the_terms_of_a_request() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    world.data(&["config", "set", "batch_size", "4"]);
    world.data(&["glossary", "translate", &id]);
    let sizes = request_sizes(&server);
    assert!(sizes.iter().all(|size| *size <= 4), "{sizes:?}");
}

// ── Plan GS: a short list of names ───────────────────────────────────────────

fn sources(list: &serde_json::Value) -> Vec<String> {
    let terms = list["terms"].as_array().unwrap().iter();
    terms
        .map(|term| term["source"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_list_is_short_and_nothing_is_lost() {
    let world = World::new();
    let (_server, id) = scanned(&world, "mz");
    let list = world.data(&["glossary", "list", &id]);
    let names = sources(&list);
    assert_eq!(names.len(), 10, "{names:?}");
    for kept in ["リン", "魔法使いリン", "案内人", "ゴールド"] {
        assert!(names.iter().any(|name| name == kept), "{kept}: {names:?}");
    }
    let lines: Vec<_> = (list["terms"].as_array().unwrap().iter())
        .map(|term| term["lines"].as_i64().unwrap())
        .collect();
    assert_eq!(lines.iter().max(), lines.first(), "{lines:?}");
    // Linked names follow each other.
    let wizard = names
        .iter()
        .position(|name| name == "魔法使いリン")
        .unwrap();
    assert_eq!(names[wizard - 1], "リン");
    assert_eq!(list["terms"][wizard]["linkedTo"], "リン");

    let word = "防御力";
    assert!(!names.iter().any(|name| name == word));
    let all = sources(&world.data(&["glossary", "list", &id, "--all"]));
    assert!(all.len() > 70 && all.iter().any(|name| name == word));
    let found = world.data(&["glossary", "list", &id, "--search", word]);
    assert!(sources(&found).iter().any(|name| name == word));
    // Once the user gave its translation, it stays.
    world.data(&["glossary", "edit", &id, word, "--target", "Défense"]);
    let names = sources(&world.data(&["glossary", "list", &id]));
    assert!(names.iter().any(|name| name == word), "{names:?}");
}

#[test]
fn contradictions_are_told_and_change_nothing() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    server.answer("リン", "Lynn");
    server.answer("魔法使いリン", "Rin the Wizard");
    let run = world.run_json(&["glossary", "translate", &id]);
    assert_eq!(run.code, 0, "{run:#?}");
    let warned = |run: &crate::world::Run| {
        let answer = run.json();
        let mut warnings = answer["warnings"].as_array().unwrap().iter();
        warnings.any(|warning| warning["code"] == "names_contradict")
    };
    assert!(warned(&run), "{run:#?}");
    // Also when the page shows neither of them.
    let run = world.run_json(&["glossary", "list", &id, "--limit", "1"]);
    assert!(warned(&run), "{run:#?}");
    let pairs = run.json()["data"]["contradictions"].clone();
    assert_eq!(pairs.as_array().unwrap().len(), 1, "{pairs}");
    assert_eq!(pairs[0]["name"]["target"], "Rin the Wizard");
    assert_eq!(pairs[0]["inside"]["target"], "Lynn");

    world.data(&["glossary", "edit", &id, "リン", "--target", "Rin"]);
    let run = world.run_json(&["glossary", "list", &id]);
    assert!(!warned(&run), "{run:#?}");
}

#[test]
fn a_corrected_name_is_applied_on_request_but_not_to_lines_written_by_hand() {
    let world = World::new();
    let (server, id) = scanned(&world, "mz");
    world.data(&["glossary", "translate", &id]);
    world.data(&["translate", &id]);
    let targets = || {
        let found = world.data(&["segments", &id, "--search", "ゴールド"])["segments"].clone();
        let target = |whole: bool| {
            let mut lines = found.as_array().unwrap().iter();
            let line = lines.find(|line| (line["source"] == "ゴールド") == whole);
            line.unwrap().clone()
        };
        (target(true), target(false))
    };
    let before = targets().1["target"].clone();

    let saved = world.data(&["glossary", "edit", &id, "ゴールド", "--target", "Or"]);
    assert_eq!(saved["linesToRedo"], 2, "{saved}");
    assert_eq!(saved["linesProtected"], 0, "{saved}");
    // The model does no better for the sentence: it keeps its translation.
    let calls = server.calls().len();
    let run = world.run_json(&["translate", &id, "--again", "ゴールド"]);
    assert_eq!(run.code, 3, "{run:#?}");
    let (name, sentence) = targets();
    assert_eq!(name["target"], "Or");
    assert_eq!(sentence["target"], before);
    // Once, and once more for the name.
    assert_eq!(server.calls().len() - calls, 2);

    server.answer("所持金は⟦ph_0⟧ゴールドです。", "Tu as ⟦ph_0⟧ en or.");
    let run = world.run_json(&["translate", &id, "--again", "ゴールド"]);
    assert_eq!(run.code, 0, "{run:#?}");
    let (_, sentence) = targets();
    assert_eq!(sentence["target"], "Tu as \\V[1] en or.");
    let calls = server.calls().len();
    let run = world.run_json(&["translate", &id, "--again", "ゴールド"]);
    assert_eq!((run.code, server.calls().len()), (0, calls), "{run:#?}");

    // A sentence written by hand is left alone.
    let edit = serde_json::json!([{ "id": sentence["id"], "target": "Il te reste \\V[1] en or." }]);
    let run = world.run_with_input(&["--json", "set", &id], &edit.to_string());
    assert_eq!(run.code, 0, "{run:#?}");
    let saved = world.data(&["glossary", "edit", &id, "ゴールド", "--target", "Pièces"]);
    assert_eq!(saved["linesToRedo"], 1, "{saved}");
    assert_eq!(saved["linesProtected"], 1, "{saved}");
    let run = world.run_json(&["translate", &id, "--again", "ゴールド"]);
    assert_eq!(run.code, 0, "{run:#?}");
    let (name, sentence) = targets();
    assert_eq!(name["target"], "Pièces");
    assert_eq!(sentence["target"], "Il te reste \\V[1] en or.");
}
