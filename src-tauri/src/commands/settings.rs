//! App settings key/value (JSON in SQLite).

use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::Value;
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSetInput {
    pub key: String,
    pub value: Value,
}

#[tauri::command]
pub fn settings_get(state: State<'_, DbState>, key: String) -> AppResult<Option<Value>> {
    state.with_conn(|conn| {
        let row: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        match row {
            None => Ok(None),
            Some(s) => serde_json::from_str(&s)
                .map(Some)
                .map_err(|e| AppError::parse(format!("settings json: {e}"))),
        }
    })
}

#[tauri::command]
pub fn settings_set(state: State<'_, DbState>, input: SettingsSetInput) -> AppResult<()> {
    let key = input.key.trim();
    if key.is_empty() {
        return Err(AppError::validation("settings key required"));
    }
    let json =
        serde_json::to_string(&input.value).map_err(|e| AppError::internal(e.to_string()))?;
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO settings (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, json],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

pub fn get_string(conn: &rusqlite::Connection, key: &str) -> AppResult<Option<String>> {
    let row: Option<String> = conn
        .query_row(
            "SELECT value_json FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    match row {
        None => Ok(None),
        Some(s) => {
            let v: Value = serde_json::from_str(&s)
                .map_err(|e| AppError::parse(format!("settings json: {e}")))?;
            Ok(v.as_str().map(|x| x.to_string()).or_else(|| {
                if v.is_string() {
                    None
                } else {
                    Some(v.to_string().trim_matches('"').to_string())
                }
            }))
        }
    }
}

pub fn get_bool(conn: &rusqlite::Connection, key: &str, default: bool) -> AppResult<bool> {
    let row: Option<String> = conn
        .query_row(
            "SELECT value_json FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    match row {
        None => Ok(default),
        Some(s) => {
            let v: Value = serde_json::from_str(&s)
                .map_err(|e| AppError::parse(format!("settings json: {e}")))?;
            Ok(v.as_bool().unwrap_or(default))
        }
    }
}

pub fn set_value(conn: &rusqlite::Connection, key: &str, value: &Value) -> AppResult<()> {
    let json = serde_json::to_string(value).map_err(|e| AppError::internal(e.to_string()))?;
    conn.execute(
        "INSERT INTO settings (key, value_json) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
        params![key, json],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    Ok(())
}

pub fn delete_key(conn: &rusqlite::Connection, key: &str) -> AppResult<()> {
    conn.execute("DELETE FROM settings WHERE key = ?1", params![key])
        .map_err(|e| AppError::db(e.to_string()))?;
    Ok(())
}

pub fn get_json(conn: &rusqlite::Connection, key: &str) -> AppResult<Option<Value>> {
    let row: Option<String> = conn
        .query_row(
            "SELECT value_json FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    match row {
        None => Ok(None),
        Some(s) => serde_json::from_str(&s)
            .map(Some)
            .map_err(|e| AppError::parse(format!("settings json: {e}"))),
    }
}
