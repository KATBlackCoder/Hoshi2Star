//! A line corrected while the game is exported (plan GJ, GJ-2). The export
//! checks every line, then writes them: a line changed in between would be in
//! the zip without having been checked.

use std::io::Read;
use std::path::Path;
use std::time::Duration;

use hoshi2star_lib::commands::export::{export_complete_project_core, export_project};
use hoshi2star_lib::commands::project::{open_project, update_segment};
use hoshi2star_lib::state::AppState;
use serde_json::{json, Value};
use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};
use tauri::Manager;

const MAPS: usize = 40;
const LINES: usize = 50;
/// Loses the code of the game: the control refuses it.
const UNCHECKED: &str = "Never checked.";

struct Game {
    app: tauri::App<MockRuntime>,
    project_id: String,
    /// Exported last.
    line: String,
    dir: tempfile::TempDir,
}

fn command(code: i64, parameters: Value) -> Value {
    json!({ "code": code, "indent": 0, "parameters": parameters })
}

/// Big enough for a correction to arrive between the check and the zip.
async fn translated_game() -> Game {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("game/www/data");
    std::fs::create_dir_all(&data).unwrap();
    let system = json!({ "gameTitle": "Test", "terms": {} });
    std::fs::write(data.join("System.json"), system.to_string()).unwrap();
    for map in 1..=MAPS {
        let mut list = Vec::new();
        for line in 1..=LINES {
            list.push(command(101, json!(["Actor1", 0, 0, 2])));
            let text = format!("所持金は\\V[1]ゴールドです。{map}-{line}");
            list.push(command(401, json!([text])));
        }
        list.push(command(0, json!([])));
        let map_file = json!({
            "displayName": "",
            "events": [null, { "id": 1, "name": "EV001", "pages": [{ "list": list }] }]
        });
        std::fs::write(data.join(format!("Map{map:03}.json")), map_file.to_string()).unwrap();
    }
    let pool = hoshi2star_lib::db::pool::init(dir.path().join("h2s.db").to_str().unwrap())
        .await
        .unwrap();
    let app = mock_builder()
        .manage(AppState::new(pool, dir.path().join("data")).unwrap())
        .build(mock_context(noop_assets()))
        .unwrap();
    let game = dir.path().join("game").to_string_lossy().to_string();
    let project = open_project(game, Some("ja".into()), Some("en".into()), app.state())
        .await
        .unwrap()
        .project;
    let db = &app.state::<AppState>().db;
    // Without a score: the check of the export gives them one.
    sqlx::query(
        "UPDATE segments SET status = 'translated', qa_score = NULL, \
                target_text = CASE WHEN source_text LIKE '所持金%' \
                    THEN 'You have \\V[1] gold. ' || rowid ELSE 'Test' END",
    )
    .execute(db)
    .await
    .unwrap();
    let line = sqlx::query_scalar("SELECT id FROM segments WHERE source_text LIKE ?")
        .bind(format!("%{MAPS}-{LINES}"))
        .fetch_one(db)
        .await
        .unwrap();
    Game {
        app,
        project_id: project.id,
        line,
        dir,
    }
}

impl Game {
    /// Correct the last line as soon as the check is over.
    async fn correct_after_the_check(&self) -> Result<(), String> {
        let db = &self.app.state::<AppState>().db;
        loop {
            let unchecked: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM segments WHERE qa_score IS NULL")
                    .fetch_one(db)
                    .await
                    .unwrap();
            if unchecked == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        self.correct().await
    }

    async fn correct(&self) -> Result<(), String> {
        update_segment(self.line.clone(), UNCHECKED.to_string(), self.app.state())
            .await
            .map(|_| ())
    }

    fn zip_holds_the_unchecked_line(&self) -> bool {
        let zip = std::fs::File::open(self.dir.path().join("game/hoshi2star.zip")).unwrap();
        let mut zip = zip::ZipArchive::new(zip).unwrap();
        let name = format!("Map{MAPS:03}.json");
        let index = (0..zip.len())
            .find(|index| {
                let file = zip.by_index(*index).unwrap();
                Path::new(file.name()).ends_with(&name)
            })
            .unwrap();
        let mut text = String::new();
        zip.by_index(index)
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        text.contains(UNCHECKED)
    }

    async fn expect_refused(&self, corrected: Result<(), String>) {
        assert!(!self.zip_holds_the_unchecked_line());
        let error = corrected.unwrap_err();
        assert!(error.starts_with("export_running: "), "{error}");
        // Its end gives the lines back.
        self.correct().await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_line_is_not_corrected_during_an_export_of_the_app() {
    let game = translated_game().await;
    let (exported, corrected) = tokio::join!(
        export_project(game.project_id.clone(), None, false, None, game.app.state()),
        game.correct_after_the_check(),
    );
    exported.unwrap();
    game.expect_refused(corrected).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_line_is_not_corrected_during_an_export_of_the_terminal() {
    let game = translated_game().await;
    let state = game.app.state::<AppState>();
    let (exported, corrected) = tokio::join!(
        export_complete_project_core(&state, &game.project_id),
        game.correct_after_the_check(),
    );
    exported.map(|_| ()).unwrap();
    game.expect_refused(corrected).await;
}
