// Hoshi2Star — entrée app (ADR-005 : lib.rs, pas main.rs)
// main.rs délègue à run() pour compatibilité mobile future.

#[cfg(feature = "cli")]
pub mod cli;
pub mod commands;
pub mod core;
pub mod db;
pub mod domain;
pub mod engines;
pub mod llm;
pub mod state;
pub mod utils;

use commands::app::updater_supported;
use commands::coverage::{get_text_coverage_status, scan_text_coverage, set_text_categories};
use commands::export::{
    export_debug_json, export_debug_project, export_project, export_qa_report, export_tm,
    preflight_export, scan_font_status, strip_font_prefixes,
};
use commands::pack::{apply_h2s_import, export_h2s_pack, preview_h2s_import};
use commands::pilot::{prepare_mv_mz_pilot, run_mv_mz_pilot};
use commands::project::{
    debug_dump_segments, delete_project, get_project_stats, get_segments, get_source_files,
    list_projects, open_project, update_segment,
};
use commands::qa::{get_qa_report, get_tm_suggestions, qa_check_segment};
use commands::resync::resync_project;
use commands::search::search_segments;
use commands::terminology::{
    archive_terminology_entry, cancel_terminology_scan, create_terminology_entry,
    delete_terminology_entries, extract_wolf_speakers, get_segment_terminology,
    get_terminology_stats, globalize_filtered_terminology_translations,
    globalize_terminology_translations, list_terminology, start_terminology_scan,
    translate_terminology_entries, update_terminology_entry, upsert_terminology_translation,
};
use commands::text_fit::{
    get_game_font, get_text_fit, preview_text_fit, scan_text_fit, set_text_fit,
    set_text_fit_override,
};
use commands::translate::{
    cancel_translation, get_provider_models, translate_all_segments, translate_segments,
};
use commands::wolf_unpack::{cancel_wolf_unpack, unpack_wolf_game};
use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("hoshi2star.db");

            // Ensure the data directory exists before connecting
            if let Some(parent) = db_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let path_str = db_path.to_str().ok_or("non-UTF-8 db path")?.to_string();

            let pool = tauri::async_runtime::block_on(db::pool::init(&path_str))
                .map_err(|e| e.to_string())?;

            app.manage(AppState::new(pool, data_dir).map_err(|error| error.to_string())?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_project,
            get_source_files,
            get_segments,
            search_segments,
            update_segment,
            export_project,
            preflight_export,
            get_text_fit,
            scan_text_fit,
            set_text_fit,
            set_text_fit_override,
            preview_text_fit,
            get_game_font,
            translate_segments,
            get_tm_suggestions,
            get_qa_report,
            qa_check_segment,
            get_provider_models,
            extract_wolf_speakers,
            export_tm,
            export_qa_report,
            export_debug_json,
            export_debug_project,
            list_projects,
            delete_project,
            get_project_stats,
            translate_all_segments,
            cancel_translation,
            debug_dump_segments,
            resync_project,
            scan_font_status,
            strip_font_prefixes,
            updater_supported,
            export_h2s_pack,
            preview_h2s_import,
            apply_h2s_import,
            prepare_mv_mz_pilot,
            run_mv_mz_pilot,
            list_terminology,
            get_segment_terminology,
            get_terminology_stats,
            create_terminology_entry,
            update_terminology_entry,
            archive_terminology_entry,
            delete_terminology_entries,
            upsert_terminology_translation,
            globalize_terminology_translations,
            globalize_filtered_terminology_translations,
            start_terminology_scan,
            cancel_terminology_scan,
            translate_terminology_entries,
            get_text_coverage_status,
            scan_text_coverage,
            set_text_categories,
            unpack_wolf_game,
            cancel_wolf_unpack,
        ]);

    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(tauri_plugin_mcp_bridge::init());
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
