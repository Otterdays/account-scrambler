use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::accounts::model::SessionData;

#[derive(Error, Debug)]
pub enum SessionError {
    #[error("Session directory error: {0}")]
    DirectoryError(String),
    #[error("Session serialization error: {0}")]
    SerializationError(String),
    #[error("Session not found for account: {0}")]
    NotFound(i64),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Manages browser session data isolated per account
pub struct SessionManager {
    base_dir: PathBuf,
}

impl SessionManager {
    /// Create a new SessionManager with the given base directory
    pub fn new(base_dir: &Path) -> Result<Self, SessionError> {
        fs::create_dir_all(base_dir).map_err(|e| {
            SessionError::DirectoryError(format!("Failed to create session dir: {}", e))
        })?;

        Ok(Self {
            base_dir: base_dir.to_path_buf(),
        })
    }

    /// Get the session directory for a specific account
    fn account_session_dir(&self, account_id: i64) -> PathBuf {
        self.base_dir.join(format!("account_{}", account_id))
    }

    /// Save session data to disk for an account
    pub fn save_session(&self, account_id: i64, session: &SessionData) -> Result<String, SessionError> {
        let session_dir = self.account_session_dir(account_id);
        fs::create_dir_all(&session_dir)?;

        // Serialize session data
        let session_json = serde_json::to_string_pretty(session)
            .map_err(|e| SessionError::SerializationError(e.to_string()))?;

        // Write to file
        let session_file = session_dir.join("session.json");
        fs::write(&session_file, &session_json)?;

        // Also save cookies in a separate file for easy browser loading
        let cookies_file = session_dir.join("cookies.json");
        let cookies_json = serde_json::to_string_pretty(&session.cookies)
            .map_err(|e| SessionError::SerializationError(e.to_string()))?;
        fs::write(&cookies_file, &cookies_json)?;

        // Save local storage
        if !session.local_storage.is_empty() {
            let storage_file = session_dir.join("local_storage.json");
            let storage_json = serde_json::to_string_pretty(&session.local_storage)
                .map_err(|e| SessionError::SerializationError(e.to_string()))?;
            fs::write(&storage_file, &storage_json)?;
        }

        Ok(session_json)
    }

    /// Load session data from disk for an account
    pub fn load_session(&self, account_id: i64) -> Result<SessionData, SessionError> {
        let session_dir = self.account_session_dir(account_id);
        let session_file = session_dir.join("session.json");

        if !session_file.exists() {
            return Err(SessionError::NotFound(account_id));
        }

        let session_json = fs::read_to_string(&session_file)?;
        let session: SessionData = serde_json::from_str(&session_json)
            .map_err(|e| SessionError::SerializationError(e.to_string()))?;

        Ok(session)
    }

    /// Check if a session exists for an account
    pub fn session_exists(&self, account_id: i64) -> bool {
        let session_dir = self.account_session_dir(account_id);
        session_dir.join("session.json").exists()
    }

    /// Delete session data for an account
    pub fn delete_session(&self, account_id: i64) -> Result<(), SessionError> {
        let session_dir = self.account_session_dir(account_id);
        if session_dir.exists() {
            fs::remove_dir_all(&session_dir)?;
        }
        Ok(())
    }

    /// Get the browser data directory for an account
    /// This is used to configure the webview with isolated storage per account
    pub fn get_browser_data_dir(&self, account_id: i64) -> PathBuf {
        self.account_session_dir(account_id).join("browser_data")
    }

    /// Create a default empty session
    pub fn create_empty_session() -> SessionData {
        SessionData {
            cookies: Vec::new(),
            local_storage: HashMap::new(),
            user_agent: None,
        }
    }

    /// Get all account IDs that have sessions
    pub fn list_sessions(&self) -> Result<Vec<i64>, SessionError> {
        let mut account_ids = Vec::new();

        if !self.base_dir.exists() {
            return Ok(account_ids);
        }

        for entry in fs::read_dir(&self.base_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("account_") {
                if let Ok(id) = name.trim_start_matches("account_").parse::<i64>() {
                    account_ids.push(id);
                }
            }
        }

        Ok(account_ids)
    }

    /// Export session as a serializable format for the frontend
    pub fn export_session_summary(&self, account_id: i64) -> Result<SessionSummary, SessionError> {
        let session = self.load_session(account_id)?;
        Ok(SessionSummary {
            account_id,
            cookie_count: session.cookies.len(),
            storage_key_count: session.local_storage.len(),
            has_user_agent: session.user_agent.is_some(),
            domains: session
                .cookies
                .iter()
                .map(|c| c.domain.clone())
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .collect(),
        })
    }
}

/// Summary of a session for display in the UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub account_id: i64,
    pub cookie_count: usize,
    pub storage_key_count: usize,
    pub has_user_agent: bool,
    pub domains: Vec<String>,
}
