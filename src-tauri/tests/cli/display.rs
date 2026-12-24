//! CL-7: what a person sees. The look itself is judged by eye.

use crate::server::MockServer;
use crate::world::{finish, World};

const ESCAPE: char = '\u{1b}';

/// Run with colours asked for, although nothing here is a terminal.
fn coloured(world: &World, args: &[&str], no_color: Option<&str>) -> crate::world::Run {
    let mut command = world.command(args);
    command.env("CLICOLOR_FORCE", "1");
    if let Some(value) = no_color {
        command.env("NO_COLOR", value);
    }
    finish(command.spawn().unwrap())
}

#[test]
fn no_color_output_has_no_escape_codes() {
    let world = World::new();
    let id = world.open(&world.game("mz"));
    let has_escapes =
        |run: &crate::world::Run| run.stdout.contains(ESCAPE) || run.stderr.contains(ESCAPE);
    for args in [
        &["status", id.as_str()][..],
        &["status", "absent"],
        &["list"],
    ] {
        assert!(has_escapes(&coloured(&world, args, None)), "{args:?}");
        assert!(!has_escapes(&coloured(&world, args, Some("1"))), "{args:?}");
        let refused = [args, &["--no-color"]].concat();
        assert!(!has_escapes(&coloured(&world, &refused, None)), "{args:?}");
        // Not a terminal: no colour unless asked for.
        assert!(!has_escapes(&world.run(args)), "{args:?}");
        // Never in JSON.
        let json = [args, &["--json"]].concat();
        assert!(!has_escapes(&coloured(&world, &json, None)), "{args:?}");
    }
}

/// A run without a terminal: no bar, no colour, a few lines on stderr.
#[test]
fn a_run_without_a_terminal_has_no_bar() {
    let world = World::new();
    let server = MockServer::start();
    let id = world.open(&world.game("mz"));
    world.use_server(&server);
    let run = world.run(&["translate", &id]);
    assert!(!run.stderr.contains(ESCAPE) && !run.stderr.contains('\r'));
    assert!(!run.stderr.contains('━'), "{run:#?}");
}

#[test]
fn json_output_never_prompts() {
    let world = World::new();
    let run = world.run_json(&[]);
    assert_eq!(run.code, 2, "{run:#?}");
    assert_eq!(run.error_code(), "missing_command");
}

#[test]
fn no_argument_without_a_terminal_exits_2() {
    let world = World::new();
    let run = world.run(&[]);
    assert_eq!(run.code, 2, "{run:#?}");
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("glossary"), "the help: {run:#?}");
}

#[test]
fn japanese_titles_stay_aligned() {
    let world = World::new();
    for (folder, name) in [
        ("a", "ドラゴン"),
        ("b", "Slime ２"),
        ("c", "Long Latin Name"),
    ] {
        let id = world.open(&world.game_named("mv", folder));
        world.execute(&format!(
            "UPDATE projects SET name = '{name}' WHERE id = '{id}'"
        ));
    }
    let run = world.run(&["list"]);
    let columns: Vec<usize> = run
        .stdout
        .lines()
        .filter_map(|line| line.find("RPG Maker").map(|at| &line[..at]))
        .map(console::measure_text_width)
        .collect();
    assert_eq!(columns.len(), 3, "{run:#?}");
    assert!(columns.iter().all(|at| *at == columns[0]), "{run:#?}");
}

/// The texts of a game are not trusted: no order to the terminal.
#[test]
fn control_characters_of_a_game_are_not_printed() {
    let world = World::new();
    let id = world.open(&world.game("mv"));
    world.execute("UPDATE segments SET source_text = 'a' || char(27) || '[2Jb'");
    let run = world.run(&["segments", &id, "--limit", "1"]);
    assert!(
        run.stdout.contains("[2Jb") && !run.stdout.contains(ESCAPE),
        "{run:#?}"
    );
}
