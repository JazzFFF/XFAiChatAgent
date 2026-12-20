//! SQLite access + embedded migrations.

mod migrate;
mod seed_catalog;

pub use seed_catalog::seed_builtin_prompts_and_characters;

use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

pub struct DbState {
    pub path: PathBuf,
    conn: Mutex<Connection>,
}

impl DbState {
    pub fn with_conn<T>(&self, f: impl FnOnce(&Connection) -> AppResult<T>) -> AppResult<T> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| AppError::internal("database lock poisoned"))?;
        f(&conn)
    }

    pub fn with_conn_mut<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> AppResult<T>,
    ) -> AppResult<T> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| AppError::internal("database lock poisoned"))?;
        f(&mut conn)
    }

    pub fn schema_version(&self) -> AppResult<i64> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT COALESCE(MAX(version), 0) FROM _migrations",
                [],
                |r| r.get(0),
            )
            .map_err(|e| AppError::db(e.to_string()))
        })
    }

    pub fn checkpoint(&self) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
                .map_err(|e| AppError::db(e.to_string()))?;
            Ok(())
        })
    }

    /// Close live connection, swap DB file, reopen + migrate.
    pub fn replace_from_file(&self, new_db: &Path) -> AppResult<()> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| AppError::internal("database lock poisoned"))?;

        let _ = guard.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        // Drop file locks by switching to an in-memory connection first.
        *guard = Connection::open_in_memory().map_err(|e| AppError::db(e.to_string()))?;

        remove_sidecar(&self.path);
        std::fs::copy(new_db, &self.path).map_err(AppError::from)?;
        remove_sidecar(&self.path);

        *guard = open_connection(&self.path)?;
        migrate::run(&guard)?;
        Ok(())
    }
}

fn remove_sidecar(db_path: &Path) {
    let wal = format!("{}-wal", db_path.display());
    let shm = format!("{}-shm", db_path.display());
    let _ = std::fs::remove_file(wal);
    let _ = std::fs::remove_file(shm);
}

/// Open (or create) `{app_data}/xfai_chat.db`, run migrations, seed defaults.
pub fn init(app: &AppHandle) -> AppResult<DbState> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::io(format!("resolve app_data_dir: {e}")))?;
    std::fs::create_dir_all(&dir).map_err(AppError::from)?;
    let path = dir.join("xfai_chat.db");
    let conn = open_connection(&path)?;
    migrate::run(&conn)?;
    seed_defaults(&conn)?;
    Ok(DbState {
        path,
        conn: Mutex::new(conn),
    })
}

fn open_connection(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(path).map_err(|e| AppError::db(e.to_string()))?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;",
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    Ok(conn)
}

fn seed_defaults(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value_json) VALUES (?1, ?2)",
        rusqlite::params!["theme", r#""system""#],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value_json) VALUES (?1, ?2)",
        rusqlite::params!["locale", r#""zh""#],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    // Default on: reduce hallucinations for new installs.
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value_json) VALUES (?1, ?2)",
        rusqlite::params!["chat.rigorous_mode", "true"],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    seed_catalog::seed_builtin_prompts_and_characters(conn)?;
    Ok(())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DbHealth {
    pub ok: bool,
    pub path: String,
    pub schema_version: i64,
    pub provider_count: i64,
}

#[tauri::command]
pub fn db_health(state: State<'_, DbState>) -> AppResult<DbHealth> {
    state.with_conn(|conn| {
        let schema_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM _migrations",
                [],
                |r| r.get(0),
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let provider_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM providers", [], |r| r.get(0))
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(DbHealth {
            ok: true,
            path: state.path.display().to_string(),
            schema_version,
            provider_count,
        })
    })
}
