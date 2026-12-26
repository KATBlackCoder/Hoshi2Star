//! CL-4: `list`, `open`, `status`, `config`, `models`, `translate`, `qa`,
//! `export`.

use std::time::{Duration, Instant};

use hoshi2star_lib::core::{project_lock::ProjectLock, run_status};
use serde_json::{json, Value};

use crate::server::{MockServer, MODEL};
use crate::world::{block_on, finish, World};

const KEY: &str = "sk-test-0123456789-secret";

fn settings_file(world: &World) -> Value {
    let text = std::fs::read_to_string(world.data_dir().join("settings.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Wait until `ready` holds, 20 seconds at most.
fn wait_until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !ready() {
        assert!(Instant::now() < deadline, "timeout: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn open_translate_qa_export_round_trip() {
    let world = World::new();
    let server = MockServer::start();
    let game = world.game("mv");
    world.use_server(&server);

    let opened = world.data(&["open", game.to_str().unwrap(), "--from", "ja", "--to", "en"]);
    let id = opened["project"]["id"].as_str().unwrap().to_string();
    assert_eq!(opened["project"]["targetLang"], "en");
    assert_eq!(opened["wasRestored"], false);

    let projects = world.data(&["list"]);
    assert_eq!(projects["projects"][0]["id"], json!(id));

    let models = world.data(&["models"]);
    assert_eq!(models["models"], json!([MODEL]));

    let run = world.run_json(&["translate", &id]);
    assert_eq!(run.code, 0, "{run:#?}");
    let summary = &run.json()["data"]["summary"];
    assert!(summary["translated"].as_u64().unwrap() > 0, "{summary}");
    assert_eq!(summary["failed"], 0);

    let status = world.data(&["status", &id[..8]]);
    assert_eq!(status["stats"]["untranslatedCount"], 0);
    assert_eq!(status["run"]["active"], false);
    assert_eq!(status["run"]["last"]["state"], "completed");

    let qa = world.data(&["qa", &id]);
    assert_eq!(qa["report"]["criticalCount"], 0, "{qa}");

    let export = world.data(&["export", &id]);
    let zip = export["zipPath"].as_str().unwrap();
    assert_eq!(zip, game.join("hoshi2star.zip").to_str().unwrap());
    assert!(std::path::Path::new(zip).is_file());

    // The same command without `--json` tells the same story to a person.
    let readable = world.run(&["status", &id]);
    assert_eq!(readable.code, 0);
    assert!(readable.stdout.contains("ja → en"), "{}", readable.stdout);
}

#[test]
fn export_refuses_untranslated_segments() {
    let world = World::new();
    let game = world.game("mv");
    let id = world.open(&game);

    let run = world.run_json(&["export", &id]);

    assert_eq!(run.code, 4, "{run:#?}");
    assert_eq!(run.error_code(), "export_untranslated");
    assert!(!game.join("hoshi2star.zip").exists());
    // No way around it.
    let forced = world.run_json(&["export", &id, "--force"]);
    assert_eq!(forced.code, 2);
}

#[test]
fn export_refuses_critical_qa() {
    let world = World::new();
    let server = MockServer::start();
    let game = world.game("mv");
    let id = world.open(&game);
    world.use_server(&server);
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE segments SET target_text = 'Or perdu.' \
         WHERE source_text LIKE '%\\V[1]%'",
    );

    let run = world.run_json(&["export", &id]);

    assert_eq!(run.code, 4, "{run:#?}");
    assert_eq!(run.error_code(), "export_critical_qa");
    assert_eq!(run.json()["error"]["details"]["criticalCount"], 1);
    let message = run.json()["error"]["message"].clone();
    assert_eq!(message, "Export refusé : 1 ligne a une erreur critique.");
    assert!(!game.join("hoshi2star.zip").exists());
}

/// It would be at the root of the zip, where the game never reads it.
#[test]
fn export_refuses_a_file_outside_the_game_folder() {
    let world = World::new();
    let server = MockServer::start();
    let game = world.game("mv");
    let id = world.open(&game);
    world.use_server(&server);
    world.data(&["translate", &id]);
    world.execute(
        "UPDATE source_files SET file_path = '/elsewhere/data/' || file_name \
         WHERE file_name = 'Map001.json'",
    );

    let run = world.run_json(&["export", &id]);

    assert_eq!(run.code, 4, "{run:#?}");
    assert_eq!(run.error_code(), "export_misplaced_file");
    let message = run.json()["error"]["message"].to_string();
    assert!(message.contains("/elsewhere/data/Map001.json"), "{message}");
    assert!(!game.join("hoshi2star.zip").exists());
}

#[test]
fn open_refuses_language_mismatch() {
    let world = World::new();
    let game = world.game("mv");
    let path = game.to_str().unwrap();
    world.data(&["open", path, "--from", "ja", "--to", "fr"]);
    let manifest = std::fs::read(game.join(".hoshi2star.json")).unwrap();

    let run = world.run_json(&["open", path, "--to", "en"]);

    assert_eq!(run.code, 2, "{run:#?}");
    assert_eq!(run.error_code(), "project_language_mismatch");
    assert_eq!(
        std::fs::read(game.join(".hoshi2star.json")).unwrap(),
        manifest,
        "refused before anything is written"
    );
    // Without a language, or with the same ones, the project opens again.
    assert_eq!(world.data(&["open", path])["wasRestored"], true);
    assert_eq!(
        world.data(&["open", path, "--to", "FR"])["wasRestored"],
        true
    );
}

#[test]
fn open_refuses_a_copied_game() {
    let world = World::new();
    let game = world.game("mv");
    world.open(&game);
    let copy = world.game_named("mv", "copie");
    std::fs::copy(game.join(".hoshi2star.json"), copy.join(".hoshi2star.json")).unwrap();

    let run = world.run_json(&["open", copy.to_str().unwrap()]);

    assert_eq!(run.code, 1, "{run:#?}");
    assert_eq!(run.error_code(), "copied_game");
    assert_eq!(
        run.json()["error"]["details"]["gamePath"],
        json!(game.to_str().unwrap())
    );
}

#[test]
fn relative_path_is_stored_absolute() {
    let world = World::new();
    let game = world.game("mv");

    let opened = world.data(&["open", "./mv"]);

    assert_eq!(opened["project"]["gamePath"], json!(game.to_str().unwrap()));
    // And the same folder written another way is the same project.
    assert_eq!(world.data(&["open", "mv/../mv"])["wasRestored"], true);
}

#[test]
fn json_stdout_is_one_object() {
    let world = World::new();
    let game = world.game("mv");
    let id = world.open(&game);
    let cases: &[(&[&str], i32)] = &[
        (&["list"], 0),
        (&["status", &id], 0),
        (&["config"], 0),
        (&["config", "show"], 0),
        (&["qa", &id], 0),
        (&["export", &id], 4),
        (&["status", "inconnu"], 2),
        (&["commande-inconnue"], 2),
        (&["open", "/dossier/absent"], 2),
        (&["--help"], 0),
        (&["translate", "--help"], 0),
        (&["--version"], 0),
    ];
    for (args, code) in cases {
        let run = world.run_json(args);
        assert_eq!(run.code, *code, "{args:?}: {run:#?}");
        let json = run.json();
        assert_eq!(json["ok"], json!(*code == 0), "{args:?}");
        assert_eq!(json["exitCode"], json!(code), "{args:?}");
    }
}

#[test]
fn api_key_never_appears_in_output() {
    let world = World::new();
    let server = MockServer::start();
    let game = world.game("mv");
    let id = world.open(&game);
    world.use_server(&server);
    let with_key = |args: &[&str]| {
        let run = finish(
            world
                .command(args)
                .env("HOSHI2STAR_API_KEY", KEY)
                .spawn()
                .unwrap(),
        );
        assert!(!run.stdout.contains(KEY), "{args:?}: {run:#?}");
        assert!(!run.stderr.contains(KEY), "{args:?}: {run:#?}");
        run
    };

    assert_eq!(with_key(&["translate", &id]).code, 0);
    assert_eq!(
        server.calls()[0].authorization.as_deref(),
        Some(format!("Bearer {KEY}").as_str()),
        "the server does receive it"
    );
    with_key(&["config"]);
    with_key(&["--json", "config", "set", "url", KEY]);
    with_key(&[
        "models",
        "--provider",
        "custom",
        "--url",
        "http://127.0.0.1:1",
    ]);
    with_key(&["--api-key", KEY]);
    with_key(&[&format!("--api-key={KEY}")]);
    with_key(&["translate", &id, KEY]);
    with_key(&["translate", &id, "--batch-size", KEY]);

    for entry in walk(&world.data_dir()) {
        let bytes = std::fs::read(&entry).unwrap();
        let found = bytes
            .windows(KEY.len())
            .any(|window| window == KEY.as_bytes());
        assert!(!found, "key written in {}", entry.display());
    }
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn config_refuses_the_api_key() {
    let world = World::new();
    for name in ["api_key", "apiKey", "api-key", "key", "token"] {
        let run = world.run_json(&["config", "set", name, KEY]);
        assert_eq!(run.code, 2, "{name}: {run:#?}");
        assert_eq!(run.error_code(), "api_key_refused");
        assert!(run.stdout.contains("HOSHI2STAR_API_KEY"));
        assert!(!run.stdout.contains(KEY) && !run.stderr.contains(KEY));
    }
    // Nor hidden in the address.
    let run = world.run_json(&[
        "config",
        "set",
        "url",
        &format!("https://u:{KEY}@pod.test/v1"),
    ]);
    assert_eq!(run.code, 2, "{run:#?}");
    assert!(!run.stdout.contains(KEY) && !run.stderr.contains(KEY));
    assert!(!world.data_dir().join("settings.json").exists());
}

#[test]
fn config_keeps_unknown_keys() {
    let world = World::new();
    std::fs::write(
        world.data_dir().join("settings.json"),
        r#"{"theme":"light","futur":{"a":[1,2]},"ollama_url":"http://pc:11434/v1","ollama_model":"ancien"}"#,
    )
    .unwrap();

    // The former keys still count, until the server is written.
    let before = world.data(&["config"]);
    assert_eq!(before["settings"]["provider_url"], "http://pc:11434/v1");
    assert_eq!(before["settings"]["provider_model"], "ancien");

    world.data(&["config", "set", "model", "nouveau"]);

    let file = settings_file(&world);
    assert_eq!(file["futur"], json!({ "a": [1, 2] }));
    assert_eq!(file["theme"], "light");
    // The server is written as a whole.
    assert_eq!(file["provider_id"], "ollama");
    assert_eq!(file["provider_url"], "http://pc:11434/v1");
    assert_eq!(file["provider_model"], "nouveau");
}

#[test]
fn config_never_overwrites_an_unreadable_file() {
    let world = World::new();
    let path = world.data_dir().join("settings.json");
    std::fs::write(&path, "{ pas du json").unwrap();

    let run = world.run_json(&["config", "set", "language", "en"]);

    assert_eq!(run.code, 1, "{run:#?}");
    assert_eq!(run.error_code(), "settings_unreadable");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ pas du json");
}

#[test]
fn flag_overrides_settings() {
    let world = World::new();
    let server = MockServer::start();
    let game = world.game("mv");
    let id = world.open(&game);
    world.data(&[
        "config",
        "set",
        "provider",
        "custom",
        "url",
        "http://127.0.0.1:1/v1",
        "model",
        "autre",
        "batch_size",
        "4",
    ]);

    let run = world.run_json(&[
        "translate",
        &id,
        "--provider",
        "custom",
        "--url",
        &server.url(),
        "--model",
        MODEL,
        "--batch-size",
        "2",
        "--limit",
        "3",
        "--rest",
        "0",
    ]);

    assert_eq!(run.code, 0, "{run:#?}");
    let used = &run.json()["data"]["server"];
    assert_eq!(used["model"], MODEL);
    assert_eq!(used["batchSize"], 2);
    assert_eq!(run.json()["data"]["summary"]["count"], 3);
    assert!(server.calls().iter().all(|call| call.texts.len() <= 2));
    // The file is not changed by a flag.
    assert_eq!(settings_file(&world)["provider_model"], "autre");
    assert_eq!(settings_file(&world)["batch_size"], 4);
}

#[test]
fn url_without_provider_is_refused() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    for args in [
        &["translate", &id, "--url", "http://127.0.0.1:1/v1"][..],
        &["models", "--url", "http://127.0.0.1:1/v1"][..],
    ] {
        let run = world.run_json(args);
        assert_eq!(run.code, 2, "{run:#?}");
        assert_eq!(run.error_code(), "url_without_provider");
    }
}

#[test]
fn ambiguous_project_name_exits_2() {
    let world = World::new();
    let a = world.open(&world.game_named("mv", "a"));
    let b = world.open(&world.game_named("mv", "b"));
    let name = world.data(&["list"])["projects"][0]["name"]
        .as_str()
        .unwrap()
        .to_string();

    let run = world.run_json(&["status", &name]);

    assert_eq!(run.code, 2, "{run:#?}");
    assert_eq!(run.error_code(), "ambiguous_project");
    let matches = run.json()["error"]["details"]["matches"].to_string();
    assert!(matches.contains(&a) && matches.contains(&b), "{matches}");
    assert_eq!(world.data(&["status", &a])["project"]["id"], json!(a));
}

#[test]
fn batch_size_above_the_profile_cap_is_refused() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    for args in [
        &["translate", &id, "--batch-size", "21"][..],
        &["translate", &id, "--profile", "eco", "--batch-size", "9"][..],
        &["config", "set", "batch_size", "21"][..],
    ] {
        let run = world.run_json(args);
        assert_eq!(run.code, 2, "{args:?}: {run:#?}");
        assert_eq!(run.error_code(), "batch_size_above_cap");
    }
}

#[test]
fn busy_project_exits_6() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mv"));
    world.use_server(&server);
    let _held = block_on(ProjectLock::acquire(&world.data_dir(), &id)).unwrap();

    for command in ["translate", "export"] {
        let run = world.run_json(&[command, &id]);
        assert_eq!(run.code, 6, "{run:#?}");
        assert_eq!(run.error_code(), "project_busy");
    }
    // Reading stays possible.
    assert_eq!(world.data(&["status", &id])["run"]["active"], true);
}

#[test]
fn provider_down_exits_5() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    let down = [
        "--provider",
        "custom",
        "--url",
        "http://127.0.0.1:1/v1",
        "--model",
        "m",
    ];
    let run = world.run_json(&[&["translate", id.as_str()], &down[..]].concat());
    assert_eq!(run.code, 5, "{run:#?}");
    assert_eq!(run.error_code(), "provider_unavailable");
    let run = world.run_json(&[
        "models",
        "--provider",
        "custom",
        "--url",
        "http://127.0.0.1:1/v1",
    ]);
    assert_eq!(run.code, 5, "{run:#?}");
}

#[cfg(unix)]
#[test]
fn sigterm_and_sighup_keep_the_finished_batches() {
    for signal in ["TERM", "HUP", "INT"] {
        let world = World::new();
        let server = MockServer::start();
        let id = world.open(&world.game("mv"));
        world.use_server(&server);
        server.slow_down(Duration::from_millis(300));

        let child = world
            .command(&["--json", "translate", &id, "--batch-size", "1"])
            .spawn()
            .unwrap();
        wait_until("a second request", || server.calls().len() >= 2);
        let killed = std::process::Command::new("kill")
            .args([format!("-{signal}"), child.id().to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        let run = finish(child);

        assert_eq!(run.code, 130, "{signal}: {run:#?}");
        let summary = run.json()["data"]["summary"].clone();
        assert_eq!(summary["cancelled"], true);
        let stats = world.data(&["status", &id]);
        assert_eq!(stats["stats"]["translatedCount"], summary["translated"]);
        assert!(summary["translated"].as_u64().unwrap() >= 1);
        assert_eq!(stats["run"]["last"]["state"], "cancelled");

        // Running it again does the rest, and only the rest.
        server.slow_down(Duration::ZERO);
        let rest = world.data(&["translate", &id]);
        assert_eq!(
            rest["summary"]["count"].as_u64().unwrap() + summary["count"].as_u64().unwrap(),
            stats["stats"]["totalSegments"].as_u64().unwrap(),
        );
    }
}

/// `nohup` lets a run outlive its terminal.
#[cfg(unix)]
#[test]
fn a_run_started_with_nohup_ignores_the_end_of_the_terminal() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mv"));
    world.use_server(&server);
    server.slow_down(Duration::from_millis(100));
    let direct = world.command(&[
        "--json",
        "translate",
        &id,
        "--limit",
        "8",
        "--batch-size",
        "1",
    ]);
    let mut command = std::process::Command::new("nohup");
    command
        .arg(direct.get_program())
        .args(direct.get_args())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let child = command.spawn().unwrap();
    wait_until("a second request", || server.calls().len() >= 2);
    std::process::Command::new("kill")
        .args(["-HUP".to_string(), child.id().to_string()])
        .status()
        .unwrap();
    let run = finish(child);
    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["summary"]["count"], 8);
}

#[test]
fn next_commands_keep_the_data_folder() {
    let world = World::new();
    let run = world.run_json(&["list"]);
    let next = run.json()["next"][0].as_str().unwrap().to_string();
    let folder = world.data_dir();
    assert!(
        next.contains("--data-dir") && next.contains(folder.to_str().unwrap()),
        "{next}"
    );
}

#[test]
fn stale_stop_request_is_ignored() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mv"));
    world.use_server(&server);
    server.slow_down(Duration::from_millis(300));

    // Meant for a run that ended long ago.
    run_status::request_stop(&world.data_dir(), &id, "un-ancien-run").unwrap();
    let run = world.run_json(&["translate", &id, "--limit", "3", "--batch-size", "1"]);
    assert_eq!(run.code, 0, "{run:#?}");
    assert_eq!(run.json()["data"]["summary"]["count"], 3);

    // The same request with the id of the running one stops it.
    let child = world
        .command(&["--json", "translate", &id, "--batch-size", "1"])
        .spawn()
        .unwrap();
    let previous = run.json()["data"]["runId"].as_str().unwrap().to_string();
    let mut run_id = None;
    wait_until("the state of the new run", || {
        run_id = run_status::read(&world.data_dir(), &id)
            .map(|status| status.run_id)
            .filter(|current| *current != previous);
        run_id.is_some()
    });
    run_status::request_stop(&world.data_dir(), &id, &run_id.unwrap()).unwrap();
    let run = finish(child);
    assert_eq!(run.code, 130, "{run:#?}");
}
