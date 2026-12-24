//! What the commands do while another process (the command-line tool, or a
//! second app) works on the same project — plan CL, CL-D8 and CL-D9. The other
//! process is a lock taken directly: the system treats it the same way.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use hoshi2star_lib::commands::coverage::set_text_categories;
use hoshi2star_lib::commands::export::{export_project, strip_font_prefixes};
use hoshi2star_lib::commands::project::{delete_project, list_projects, update_segment};
use hoshi2star_lib::commands::resync::resync_project;
use hoshi2star_lib::commands::terminology::{
    extract_wolf_speakers, start_terminology_scan_with_app, SCAN_DONE_EVENT,
};
use hoshi2star_lib::commands::wolf_unpack::{unpack_wolf_game_with_app, WOLF_UNPACK_BUSY};
use hoshi2star_lib::core::project_lock::{ProjectLock, WolfUnpackLock};
use hoshi2star_lib::db;
use hoshi2star_lib::state::AppState;
use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};
use tauri::{Listener, Manager};

const PROJECT: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";

async fn app_with_project(dir: &std::path::Path) -> tauri::App<MockRuntime> {
    let pool = db::pool::init(dir.join("h2s.db").to_str().unwrap())
        .await
        .unwrap();
    let game = dir.join("game");
    std::fs::create_dir_all(&game).unwrap();
    sqlx::query("INSERT INTO projects (id, name, engine, game_path) VALUES (?, 'P', 'mv_mz', ?)")
        .bind(PROJECT)
        .bind(game.to_string_lossy().into_owned())
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO source_files (id, project_id, file_name, file_path, file_type) \
         VALUES ('f1', ?, 'Map001.json', '/nonexistent/Map001.json', 'map')",
    )
    .bind(PROJECT)
    .execute(&pool)
    .await
    .unwrap();
    // `copied` is a source left as a target by an old version: a run picks it
    // up again, like the untranslated line.
    for (id, target, status) in [
        ("pending", "", "untranslated"),
        ("copied", "勇者", "needs_review"),
        ("done", "Hero", "translated"),
    ] {
        sqlx::query(
            "INSERT INTO segments \
             (id, source_file_id, json_key, source_text, target_text, status) \
             VALUES (?, 'f1', ?, '勇者', ?, ?)",
        )
        .bind(id)
        .bind(format!("/{id}"))
        .bind(target)
        .bind(status)
        .execute(&pool)
        .await
        .unwrap();
    }
    mock_builder()
        .manage(AppState::new(pool, dir.join("data")).unwrap())
        .build(mock_context(noop_assets()))
        .unwrap()
}

async fn hold(app: &tauri::App<MockRuntime>) -> ProjectLock {
    ProjectLock::acquire(&app.state::<AppState>().data_dir, PROJECT)
        .await
        .unwrap()
}

async fn target(app: &tauri::App<MockRuntime>, id: &str) -> String {
    sqlx::query_scalar("SELECT target_text FROM segments WHERE id = ?")
        .bind(id)
        .fetch_one(&app.state::<AppState>().db)
        .await
        .unwrap()
}

#[tokio::test]
async fn pending_segment_edit_is_refused_during_a_run() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let run = hold(&app).await;

    for id in ["pending", "copied"] {
        let before = target(&app, id).await;
        let error = update_segment(id.into(), "Héros".into(), app.state())
            .await
            .unwrap_err();
        assert!(error.starts_with("segment_pending_in_run"), "{id}: {error}");
        assert_eq!(target(&app, id).await, before);
    }

    drop(run);
    update_segment("pending".into(), "Héros".into(), app.state())
        .await
        .unwrap();
    assert_eq!(target(&app, "pending").await, "Héros");
}

#[tokio::test]
async fn translated_segment_edit_is_allowed_during_a_run() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let _run = hold(&app).await;

    let saved = update_segment("done".into(), "Champion".into(), app.state())
        .await
        .unwrap();
    assert_eq!(saved.target_text, "Champion");
}

#[tokio::test]
async fn operations_that_replace_segments_are_refused_during_a_run() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let _run = hold(&app).await;
    let id = || PROJECT.to_string();

    let refusals = [
        (
            "delete_project",
            delete_project(id(), app.state()).await.err(),
        ),
        (
            "strip_font_prefixes",
            strip_font_prefixes(id(), app.state()).await.err(),
        ),
        (
            "set_text_categories",
            set_text_categories(id(), Vec::new(), app.state())
                .await
                .err(),
        ),
        (
            "resync_project",
            resync_project(id(), true, app.handle().clone(), app.state())
                .await
                .err(),
        ),
        (
            "start_terminology_scan",
            start_terminology_scan_with_app(id(), app.handle().clone(), &app.state::<AppState>())
                .await
                .err(),
        ),
        (
            "extract_wolf_speakers",
            extract_wolf_speakers(id(), "ja-en".into(), app.state())
                .await
                .err(),
        ),
    ];
    for (command, error) in refusals {
        let error = error.unwrap_or_else(|| panic!("{command} was accepted"));
        assert!(error.contains("project_busy"), "{command}: {error}");
    }
    assert_eq!(list_projects(app.state()).await.unwrap().len(), 1);
}

/// Reading, previewing and exporting from the app are not concerned.
#[tokio::test]
async fn other_commands_ignore_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let _run = hold(&app).await;

    let preview = resync_project(PROJECT.into(), false, app.handle().clone(), app.state()).await;
    let export = export_project(PROJECT.into(), None, false, None, app.state()).await;
    for error in [preview.err(), export.err()].into_iter().flatten() {
        assert!(!error.contains("project_busy"), "{error}");
    }
}

/// The scan holds the project while it runs, and lets it go before it says so:
/// the interface may start something else at once.
#[tokio::test]
async fn a_scan_holds_the_project_until_it_reports_its_end() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let data_dir = app.state::<AppState>().data_dir.clone();
    let free_at_the_end = Arc::new(Mutex::new(None));
    let seen = free_at_the_end.clone();
    let probe_dir = data_dir.clone();
    app.listen(SCAN_DONE_EVENT, move |_| {
        *seen.lock().unwrap() = Some(ProjectLock::for_edit(&probe_dir, PROJECT).is_ok());
    });

    start_terminology_scan_with_app(
        PROJECT.into(),
        app.handle().clone(),
        &app.state::<AppState>(),
    )
    .await
    .unwrap();
    assert!(ProjectLock::for_edit(&data_dir, PROJECT).is_err());

    for _ in 0..400 {
        if free_at_the_end.lock().unwrap().is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(*free_at_the_end.lock().unwrap(), Some(true));
}

/// A decryption in another process shares the key file of `unwolf`.
#[tokio::test]
async fn wolf_decryption_is_refused_while_another_process_runs_one() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_project(dir.path()).await;
    let state = app.state::<AppState>();
    let _other = WolfUnpackLock::try_acquire(&state.data_dir).unwrap();

    for _ in 0..2 {
        // Twice: a refusal must not leave this process marked as running.
        let error = unpack_wolf_game_with_app(
            dir.path().join("game").to_string_lossy().into_owned(),
            app.handle().clone(),
            &state,
        )
        .await
        .unwrap_err();
        assert!(error.starts_with(WOLF_UNPACK_BUSY), "{error}");
        assert!(!state
            .wolf_unpack_running
            .load(std::sync::atomic::Ordering::SeqCst));
    }
}
