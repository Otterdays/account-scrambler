use rusqlite::{Connection, params, Result as SqlResult};
use std::path::Path;
use std::sync::Mutex;
use thiserror::Error;

use super::model::{Account, AccountWithStatus, ServiceType};

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Account not found: {0}")]
    NotFound(i64),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Open or create the database at the given path
    pub fn open(db_path: &Path) -> Result<Self, StorageError> {
        let conn = Connection::open(db_path)?;

        // Enable WAL mode for better concurrent access
        conn.execute_batch("PRAGMA journal_mode=WAL;")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_tables()?;
        Ok(db)
    }

    /// Initialize database tables
    fn init_tables(&self) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS accounts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                service TEXT NOT NULL CHECK(service IN ('github', 'google')),
                email TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                encrypted_creds BLOB,
                session_data TEXT,
                is_active INTEGER NOT NULL DEFAULT 0,
                session_valid INTEGER NOT NULL DEFAULT 0,
                last_used TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            -- Ensure only one account is active at a time
            CREATE INDEX IF NOT EXISTS idx_accounts_active ON accounts(is_active);
            ",
        )?;
        Ok(())
    }

    /// Add a new account
    pub fn add_account(
        &self,
        service: &ServiceType,
        email: &str,
        label: &str,
    ) -> Result<Account, StorageError> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO accounts (service, email, label) VALUES (?1, ?2, ?3)",
            params![service.to_string(), email, label],
        )?;

        let id = conn.last_insert_rowid();

        Ok(Account {
            id,
            service: service.clone(),
            email: email.to_string(),
            label: label.to_string(),
            is_active: false,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    /// Get all accounts with status info
    pub fn get_accounts(&self) -> Result<Vec<AccountWithStatus>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, service, email, label, is_active, created_at, session_valid, last_used
             FROM accounts ORDER BY created_at DESC",
        )?;

        let accounts = stmt
            .query_map([], |row| {
                let service_str: String = row.get(1)?;
                Ok(AccountWithStatus {
                    id: row.get(0)?,
                    service: ServiceType::from_str(&service_str).unwrap_or(ServiceType::Github),
                    email: row.get(2)?,
                    label: row.get(3)?,
                    is_active: row.get::<_, bool>(4)?,
                    created_at: row.get(5)?,
                    session_valid: row.get::<_, bool>(5)?,
                    last_used: row.get(7)?,
                })
            })?
            .collect::<SqlResult<Vec<_>>>()?;

        Ok(accounts)
    }

    /// Get a single account by ID
    pub fn get_account(&self, id: i64) -> Result<Account, StorageError> {
        let conn = self.conn.lock().unwrap();
        let account = conn
            .prepare("SELECT id, service, email, label, is_active, created_at FROM accounts WHERE id = ?1")?
            .query_row(params![id], |row| {
                let service_str: String = row.get(1)?;
                Ok(Account {
                    id: row.get(0)?,
                    service: ServiceType::from_str(&service_str).unwrap_or(ServiceType::Github),
                    email: row.get(2)?,
                    label: row.get(3)?,
                    is_active: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .map_err(|_| StorageError::NotFound(id))?;

        Ok(account)
    }

    /// Remove an account by ID
    pub fn remove_account(&self, id: i64) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        Ok(())
    }

    /// Set the active account (deactivates all others)
    pub fn set_active_account(&self, id: i64) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();

        // Verify account exists
        let exists: bool = conn
            .prepare("SELECT COUNT(*) > 0 FROM accounts WHERE id = ?1")?
            .query_row(params![id], |row| row.get(0))?;

        if !exists {
            return Err(StorageError::NotFound(id));
        }

        // Deactivate all, then activate the target
        conn.execute_batch(&format!(
            "UPDATE accounts SET is_active = 0;
             UPDATE accounts SET is_active = 1, last_used = datetime('now') WHERE id = {};",
            id
        ))?;

        Ok(())
    }

    /// Get the currently active account
    pub fn get_active_account(&self) -> Result<Option<Account>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let result = conn
            .prepare("SELECT id, service, email, label, is_active, created_at FROM accounts WHERE is_active = 1")?
            .query_row([], |row| {
                let service_str: String = row.get(1)?;
                Ok(Account {
                    id: row.get(0)?,
                    service: ServiceType::from_str(&service_str).unwrap_or(ServiceType::Github),
                    email: row.get(2)?,
                    label: row.get(3)?,
                    is_active: true,
                    created_at: row.get(5)?,
                })
            });

        match result {
            Ok(account) => Ok(Some(account)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(StorageError::Database(e)),
        }
    }

    /// Save session data for an account
    pub fn save_session_data(&self, id: i64, session_json: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute(
            "UPDATE accounts SET session_data = ?1, session_valid = 1 WHERE id = ?2",
            params![session_json, id],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        Ok(())
    }

    /// Load session data for an account
    pub fn load_session_data(&self, id: i64) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let result = conn
            .prepare("SELECT session_data FROM accounts WHERE id = ?1")?
            .query_row(params![id], |row| row.get::<_, String>(0));

        match result {
            Ok(data) => Ok(Some(data)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(StorageError::Database(e)),
        }
    }

    /// Save encrypted credentials for an account
    pub fn save_credentials(&self, id: i64, encrypted_blob: &[u8]) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        let affected = conn.execute(
            "UPDATE accounts SET encrypted_creds = ?1 WHERE id = ?2",
            params![encrypted_blob, id],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        Ok(())
    }

    /// Load encrypted credentials for an account
    pub fn load_credentials(&self, id: i64) -> Result<Option<Vec<u8>>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let result = conn
            .prepare("SELECT encrypted_creds FROM accounts WHERE id = ?1")?
            .query_row(params![id], |row| row.get::<_, Vec<u8>>(0));

        match result {
            Ok(data) => Ok(Some(data)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(StorageError::Database(e)),
        }
    }

    /// Get or create an app setting
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let result = conn
            .prepare("SELECT value FROM app_settings WHERE key = ?1")?
            .query_row(params![key], |row| row.get::<_, String>(0));

        match result {
            Ok(val) => Ok(Some(val)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(StorageError::Database(e)),
        }
    }

    /// Set an app setting
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }
}
