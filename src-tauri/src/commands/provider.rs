//! Provider CRUD + API key vault wiring (REQ-001 / 007 / 010 / 017).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::vault::{self, Vault};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

const KINDS: &[&str] = &["openai_compat", "ollama"];

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub base_url: String,
    pub timeout_secs: i64,
    pub has_key: bool,
    pub key_hint: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUpsert {
    pub id: Option<String>,
    pub name: String,
    pub kind: String,
    pub base_url: String,
    pub timeout_secs: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSetKey {
    pub id: String,
    pub key: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyHintOut {
    pub hint: String,
}

fn validate_kind(kind: &str) -> AppResult<()> {
    if KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(AppError::validation(format!(
            "unsupported provider kind: {kind} (allowed: openai_compat, ollama)"
        )))
    }
}

fn validate_base_url(url: &str) -> AppResult<()> {
    let u = url.trim();
    if u.is_empty() {
        return Err(AppError::validation("baseUrl must not be empty"));
    }
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err(AppError::validation(
            "baseUrl must start with http:// or https://",
        ));
    }
    Ok(())
}

fn map_provider(row: &rusqlite::Row<'_>) -> rusqlite::Result<Provider> {
    let key_hint: Option<String> = row.get(7)?;
    Ok(Provider {
        id: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        base_url: row.get(3)?,
        timeout_secs: row.get(4)?,
        has_key: key_hint.is_some(),
        key_hint,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

const SELECT_PROVIDER: &str = "
SELECT p.id, p.name, p.kind, p.base_url, p.timeout_secs, p.created_at, p.updated_at,
       s.key_hint
FROM providers p
LEFT JOIN provider_secrets s ON s.provider_id = p.id
";

fn load_provider(conn: &rusqlite::Connection, id: &str) -> AppResult<Provider> {
    conn.query_row(
        &format!("{SELECT_PROVIDER} WHERE p.id = ?1"),
        params![id],
        map_provider,
    )
    .optional()
    .map_err(|e| AppError::db(e.to_string()))?
    .ok_or_else(|| AppError::not_found("provider not found"))
}

#[tauri::command]
pub fn provider_list(state: State<'_, DbState>) -> AppResult<Vec<Provider>> {
    state.with_conn(|conn| {
        let mut stmt = conn
            .prepare(&format!("{SELECT_PROVIDER} ORDER BY p.name COLLATE NOCASE"))
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], map_provider)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn provider_upsert(state: State<'_, DbState>, input: ProviderUpsert) -> AppResult<Provider> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("name must not be empty"));
    }
    validate_kind(input.kind.trim())?;
    validate_base_url(&input.base_url)?;
    let base_url = input.base_url.trim().trim_end_matches('/').to_string();
    let kind = input.kind.trim().to_string();
    let timeout = input.timeout_secs.unwrap_or(120).clamp(5, 600);
    let now = now_secs();

    state.with_conn(|conn| {
        if let Some(ref id) = input.id {
            let exists: bool = conn
                .query_row(
                    "SELECT 1 FROM providers WHERE id = ?1",
                    params![id],
                    |_| Ok(true),
                )
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?
                .unwrap_or(false);
            if !exists {
                return Err(AppError::not_found("provider not found"));
            }
            conn.execute(
                "UPDATE providers SET name=?1, kind=?2, base_url=?3, timeout_secs=?4, updated_at=?5 WHERE id=?6",
                params![name, kind, base_url, timeout, now, id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            load_provider(conn, id)
        } else {
            let id = new_id();
            conn.execute(
                "INSERT INTO providers (id, name, kind, base_url, timeout_secs, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
                params![id, name, kind, base_url, timeout, now],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            load_provider(conn, &id)
        }
    })
}

#[tauri::command]
pub fn provider_delete(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    id: String,
) -> AppResult<()> {
    let vault_ref: Option<String> = state.with_conn(|conn| {
        conn.query_row(
            "SELECT vault_ref FROM provider_secrets WHERE provider_id = ?1",
            params![id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))
    })?;

    state.with_conn(|conn| {
        let n = conn
            .execute("DELETE FROM providers WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("provider not found"));
        }
        Ok(())
    })?;

    if let Some(r) = vault_ref {
        let _ = vault.delete(&r);
    }
    Ok(())
}

#[tauri::command]
pub fn provider_set_key(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    input: ProviderSetKey,
) -> AppResult<KeyHintOut> {
    let key = input.key.trim();
    if key.is_empty() {
        return Err(AppError::validation("API key must not be empty"));
    }

    let old_ref: Option<String> = state.with_conn(|conn| {
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM providers WHERE id = ?1",
                params![input.id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false);
        if !exists {
            return Err(AppError::not_found("provider not found"));
        }
        conn.query_row(
            "SELECT vault_ref FROM provider_secrets WHERE provider_id = ?1",
            params![input.id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))
    })?;

    let (vault_ref, _backend) = vault.store(key)?;
    let hint = vault::key_hint(key);

    if let Err(e) = state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO provider_secrets (provider_id, vault_ref, key_hint) VALUES (?1, ?2, ?3)
             ON CONFLICT(provider_id) DO UPDATE SET vault_ref=excluded.vault_ref, key_hint=excluded.key_hint",
            params![input.id, vault_ref, hint],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    }) {
        let _ = vault.delete(&vault_ref);
        return Err(e);
    }

    if let Some(old) = old_ref {
        if old != vault_ref {
            let _ = vault.delete(&old);
        }
    }

    Ok(KeyHintOut { hint })
}

#[tauri::command]
pub fn provider_clear_key(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    id: String,
) -> AppResult<()> {
    let vault_ref: Option<String> = state.with_conn(|conn| {
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM providers WHERE id = ?1",
                params![id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false);
        if !exists {
            return Err(AppError::not_found("provider not found"));
        }
        let row = conn
            .query_row(
                "SELECT vault_ref FROM provider_secrets WHERE provider_id = ?1",
                params![id],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        if row.is_some() {
            conn.execute(
                "DELETE FROM provider_secrets WHERE provider_id = ?1",
                params![id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        }
        Ok(row)
    })?;

    if let Some(r) = vault_ref {
        let _ = vault.delete(&r);
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderTestResult {
    pub ok: bool,
    pub latency_ms: u64,
}

#[tauri::command]
pub async fn provider_test(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    id: String,
) -> AppResult<ProviderTestResult> {
    let ctx = crate::commands::model::load_provider_http_ctx(&state, &vault, &id)?;
    let latency_ms = crate::providers::test_connection(
        &ctx.kind,
        &ctx.base_url,
        ctx.api_key.as_ref(),
        ctx.timeout_secs,
    )
    .await?;
    Ok(ProviderTestResult {
        ok: true,
        latency_ms,
    })
}
