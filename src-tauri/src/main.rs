#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod browser;
mod commands;

use accounts::Database;
use browser::SessionManager;

fn main() {
    // Determine data directory
    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("account-scrambler");

    std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");

    // Initialize database
    let db_path = data_dir.join("accounts.db");
    let database = Database::open(&db_path).expect("Failed to initialize database");

    // Initialize session manager
    let sessions_dir = data_dir.join("sessions");
    let session_manager =
        SessionManager::new(&sessions_dir).expect("Failed to initialize session manager");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(database)
        .manage(session_manager)
        .invoke_handler(tauri::generate_handler![
            commands::get_accounts,
            commands::add_account,
            commands::remove_account,
            commands::set_active_account,
            commands::get_active_account,
            commands::launch_browser,
            commands::save_session,
            commands::load_session,
            commands::navigate_to,
            commands::start_github_login,
            commands::start_google_login,
            commands::open_in_browser,
            commands::get_login_url,
            commands::get_app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
