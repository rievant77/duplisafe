use std::path::Path;
use std::sync::OnceLock;

use parking_lot::Mutex;
use rusqlite::{Connection, params};

use crate::models::{ActionLog, AppSettings};

static DB: OnceLock<Mutex<Connection>> = OnceLock::new();

pub fn init_db(app_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = app_dir.join("duplisafe.db");
    let conn = Connection::open(db_path)?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS hash_cache (
            path TEXT PRIMARY KEY,
            size INTEGER NOT NULL,
            modified TEXT NOT NULL,
            hash TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS action_log (
            id TEXT PRIMARY KEY,
            action_type TEXT NOT NULL,
            file_path TEXT NOT NULL,
            destination_path TEXT,
            status TEXT NOT NULL,
            error_message TEXT,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );"
    )?;

    DB.set(Mutex::new(conn)).ok();
    Ok(())
}

pub fn get_db() -> &'static Mutex<Connection> {
    DB.get().expect("DB not initialized")
}

pub fn get_cached_hash(path: &str, size: u64, modified: &str) -> Option<String> {
    let db = get_db().lock();
    db.query_row(
        "SELECT hash FROM hash_cache WHERE path = ?1 AND size = ?2 AND modified = ?3",
        params![path, size, modified],
        |row| row.get(0),
    ).ok()
}

pub fn set_cached_hash(path: &str, size: u64, modified: &str, hash: &str) {
    let db = get_db().lock();
    db.execute(
        "INSERT OR REPLACE INTO hash_cache (path, size, modified, hash) VALUES (?1, ?2, ?3, ?4)",
        params![path, size, modified, hash],
    ).ok();
}

pub fn log_action(log: &ActionLog) {
    let db = get_db().lock();
    db.execute(
        "INSERT INTO action_log (id, action_type, file_path, destination_path, status, error_message, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![log.id, log.action_type, log.file_path, log.destination_path, log.status, log.error_message, log.created_at],
    ).ok();
}

pub fn get_settings() -> AppSettings {
    let db = get_db().lock();
    let json: String = db.query_row(
        "SELECT value FROM settings WHERE key = 'app_settings'",
        [],
        |row| row.get(0),
    ).unwrap_or_else(|_| "{}".to_string());
    serde_json::from_str(&json).unwrap_or_default()
}

pub fn get_action_logs() -> Vec<ActionLog> {
    let db = get_db().lock();
    let mut stmt = db.prepare(
        "SELECT id, action_type, file_path, destination_path, status, error_message, created_at FROM action_log ORDER BY created_at DESC LIMIT 200"
    ).unwrap();
    stmt.query_map([], |row| {
        Ok(ActionLog {
            id: row.get(0)?,
            action_type: row.get(1)?,
            file_path: row.get(2)?,
            destination_path: row.get(3)?,
            status: row.get(4)?,
            error_message: row.get(5)?,
            created_at: row.get(6)?,
        })
    }).unwrap().filter_map(|r| r.ok()).collect()
}

pub fn save_settings(settings: &AppSettings) {
    let db = get_db().lock();
    let json = serde_json::to_string(settings).unwrap_or_default();
    db.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('app_settings', ?1)",
        params![json],
    ).ok();
}
