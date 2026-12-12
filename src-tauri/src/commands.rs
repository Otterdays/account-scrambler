use tauri::{AppHandle, State};
use tauri_plugin_shell::ShellExt;

use crate::accounts::{Account, AccountWithStatus, Database, ServiceType};
use crate::browser::SessionManager;

/// Get all accounts with their status
#[tauri::command]
pub fn get_accounts(db: State<'_, Database>) -> Result<Vec<AccountWithStatus>, String> {
    db.get_accounts().map_err(|e| e.to_string())
}

/// Add a new account
#[tauri::command]
pub fn add_account(
    db: State<'_, Database>,
    service: String,
    email: String,
    label: String,
) -> Result<Account, String> {
    let service_type = ServiceType::from_str(&service)
        .ok_or_else(|| format!("Unsupported service: {}", service))?;

    db.add_account(&service_type, &email, &label)
        .map_err(|e| e.to_string())
}

/// Remove an account
#[tauri::command]
pub fn remove_account(
    db: State<'_, Database>,
    session_mgr: State<'_, SessionManager>,
    id: i64,
) -> Result<(), String> {
    // Delete session data first
    let _ = session_mgr.delete_session(id);
    // Remove from database
    db.remove_account(id).map_err(|e| e.to_string())
}

/// Set the active account
#[tauri::command]
pub fn set_active_account(db: State<'_, Database>, id: i64) -> Result<(), String> {
    db.set_active_account(id).map_err(|e| e.to_string())
}

/// Get the currently active account
#[tauri::command]
pub fn get_active_account(db: State<'_, Database>) -> Result<Option<Account>, String> {
    db.get_active_account().map_err(|e| e.to_string())
}

/// Launch browser with the given account's session
#[tauri::command]
pub fn launch_browser(
    _app: AppHandle,
    session_mgr: State<'_, SessionManager>,
    account_id: i64,
) -> Result<(), String> {
    let browser_dir = session_mgr.get_browser_data_dir(account_id);
    std::fs::create_dir_all(&browser_dir).map_err(|e| e.to_string())?;
    Ok(())
}

/// Save the current session for an account
#[tauri::command]
pub fn save_session(
    db: State<'_, Database>,
    session_mgr: State<'_, SessionManager>,
    account_id: i64,
) -> Result<(), String> {
    let session = match session_mgr.load_session(account_id) {
        Ok(s) => s,
        Err(_) => SessionManager::create_empty_session(),
    };

    let session_json = session_mgr
        .save_session(account_id, &session)
        .map_err(|e| e.to_string())?;

    db.save_session_data(account_id, &session_json)
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Load session for an account
#[tauri::command]
pub fn load_session(
    db: State<'_, Database>,
    session_mgr: State<'_, SessionManager>,
    account_id: i64,
) -> Result<(), String> {
    if let Some(session_json) = db
        .load_session_data(account_id)
        .map_err(|e| e.to_string())?
    {
        let session: crate::accounts::model::SessionData =
            serde_json::from_str(&session_json).map_err(|e| e.to_string())?;

        session_mgr
            .save_session(account_id, &session)
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Navigate the browser to a URL
#[tauri::command]
pub fn navigate_to(_app: AppHandle, url: String) -> Result<(), String> {
    if url.starts_with("http://") || url.starts_with("https://") {
        Ok(())
    } else {
        Err("Invalid URL: must start with http:// or https://".to_string())
    }
}

/// Start GitHub login flow for an account
/// Returns JSON with verification_uri, user_code, and expires_in
#[tauri::command]
pub async fn start_github_login(
    _app: AppHandle,
    _account_id: i64,
) -> Result<String, String> {
    let device_code = crate::browser::auth::start_github_device_flow()
        .await
        .map_err(|e| e.to_string())?;

    // Return structured data as JSON so the frontend can display it nicely
    Ok(serde_json::json!({
        "verification_uri": device_code.verification_uri,
        "user_code": device_code.user_code,
        "expires_in": device_code.expires_in,
        "interval": device_code.interval,
    }).to_string())
}

/// Start Google login flow for an account
/// Returns the Google OAuth URL
#[tauri::command]
pub async fn start_google_login(
    _app: AppHandle,
    account_id: i64,
) -> Result<String, String> {
    let state = format!("account_{}", account_id);
    let auth_url = crate::browser::auth::generate_google_auth_url(&state);
    Ok(auth_url)
}

/// Open a URL in the system's default browser
#[tauri::command]
pub fn open_in_browser(app: AppHandle, url: String) -> Result<(), String> {
    app.shell()
        .open(&url, None)
        .map_err(|e| format!("Failed to open browser: {}", e))
}

/// Get the direct login URL for a service (opens the standard login page)
#[tauri::command]
pub fn get_login_url(service: String) -> Result<String, String> {
    match service.as_str() {
        "github" => Ok("https://github.com/login".to_string()),
        "google" => Ok("https://accounts.google.com/AddSession".to_string()),
        _ => Err(format!("Unknown service: {}", service)),
    }
}

/// Get the app version
#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
