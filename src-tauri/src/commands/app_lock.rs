//! App lock: salted SHA-256 password in settings (P1.x D).

use crate::commands::settings;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri::State;

const KEY_HASH: &str = "app_lock.hash";
const KEY_SALT: &str = "app_lock.salt";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLockStatus {
    pub enabled: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLockPasswordInput {
    pub password: String,
}

fn hash_password(password: &str, salt_hex: &str) -> AppResult<String> {
    let salt = hex::decode(salt_hex).map_err(|e| AppError::internal(format!("bad salt: {e}")))?;
    let mut hasher = Sha256::new();
    hasher.update(b"xfai-app-lock-v1");
    hasher.update(&salt);
    hasher.update(password.as_bytes());
    Ok(hex::encode(hasher.finalize()))
}

fn random_salt_hex() -> String {
    let mut buf = [0u8; 16];
    rand::rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

#[tauri::command]
pub fn app_lock_status(state: State<'_, DbState>) -> AppResult<AppLockStatus> {
    state.with_conn(|conn| {
        let hash = settings::get_string(conn, KEY_HASH)?;
        Ok(AppLockStatus {
            enabled: hash.as_ref().map(|h| !h.is_empty()).unwrap_or(false),
        })
    })
}

#[tauri::command]
pub fn app_lock_set_password(
    state: State<'_, DbState>,
    input: AppLockPasswordInput,
) -> AppResult<()> {
    let password = input.password.trim();
    if password.len() < 4 {
        return Err(AppError::validation("password must be at least 4 characters"));
    }
    let salt = random_salt_hex();
    let hash = hash_password(password, &salt)?;
    state.with_conn(|conn| {
        settings::set_value(conn, KEY_SALT, &json!(salt))?;
        settings::set_value(conn, KEY_HASH, &json!(hash))?;
        Ok(())
    })
}

#[tauri::command]
pub fn app_lock_verify(
    state: State<'_, DbState>,
    input: AppLockPasswordInput,
) -> AppResult<bool> {
    state.with_conn(|conn| {
        let hash = settings::get_string(conn, KEY_HASH)?.unwrap_or_default();
        let salt = settings::get_string(conn, KEY_SALT)?.unwrap_or_default();
        if hash.is_empty() || salt.is_empty() {
            return Ok(true);
        }
        let candidate = hash_password(input.password.trim(), &salt)?;
        Ok(constant_time_eq(candidate.as_bytes(), hash.as_bytes()))
    })
}

#[tauri::command]
pub fn app_lock_clear(
    state: State<'_, DbState>,
    input: AppLockPasswordInput,
) -> AppResult<()> {
    let ok = app_lock_verify_inner(&state, input.password.trim())?;
    if !ok {
        return Err(AppError::auth("incorrect password"));
    }
    state.with_conn(|conn| {
        settings::delete_key(conn, KEY_HASH)?;
        settings::delete_key(conn, KEY_SALT)?;
        Ok(())
    })
}

fn app_lock_verify_inner(state: &DbState, password: &str) -> AppResult<bool> {
    state.with_conn(|conn| {
        let hash = settings::get_string(conn, KEY_HASH)?.unwrap_or_default();
        let salt = settings::get_string(conn, KEY_SALT)?.unwrap_or_default();
        if hash.is_empty() || salt.is_empty() {
            return Ok(true);
        }
        let candidate = hash_password(password, &salt)?;
        Ok(constant_time_eq(candidate.as_bytes(), hash.as_bytes()))
    })
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
