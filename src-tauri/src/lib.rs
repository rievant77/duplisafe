mod commands;
mod db;
mod models;
mod scanner;

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::new())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let app_dir = app.path().app_data_dir().unwrap_or_default();
            std::fs::create_dir_all(&app_dir).ok();
            db::init_db(&app_dir)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_scan,
            commands::pause_scan,
            commands::resume_scan,
            commands::cancel_scan,
            commands::get_scan_results,
            commands::delete_to_recycle_bin,
            commands::move_to_folder,
            commands::export_csv,
            commands::export_json,
            commands::get_settings,
            commands::save_settings,
            commands::get_action_logs,
            commands::read_file_preview,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
