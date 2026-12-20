//! Model list from DB + refresh from remote provider.

use crate::commands::util::new_id;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::providers;
use crate::vault::Vault;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use tauri::State;
use zeroize::Zeroizing;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: String,
    pub provider_id: String,
    pub model_id: String,
    pub display_name: Option<String>,
    pub caps_json: Option<String>,
}

fn map_model(row: &rusqlite::Row<'_>) -> rusqlite::Result<Model> {
    Ok(Model {
        id: row.get(0)?,
        provider_id: row.get(1)?,
        model_id: row.get(2)?,
        display_name: row.get(3)?,
        caps_json: row.get(4)?,
    })
}

pub(crate) struct ProviderHttpCtx {
    pub kind: String,
    pub base_url: String,
    pub timeout_secs: i64,
    pub api_key: Option<Zeroizing<String>>,
}

pub(crate) fn load_provider_http_ctx(
    state: &DbState,
    vault: &Vault,
    provider_id: &str,
) -> AppResult<ProviderHttpCtx> {
    let (kind, base_url, timeout_secs, vault_ref): (String, String, i64, Option<String>) =
        state.with_conn(|conn| {
            conn.query_row(
                "SELECT p.kind, p.base_url, p.timeout_secs, s.vault_ref
                 FROM providers p
                 LEFT JOIN provider_secrets s ON s.provider_id = p.id
                 WHERE p.id = ?1",
                params![provider_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .ok_or_else(|| AppError::not_found("provider not found"))
        })?;

    let api_key = match vault_ref {
        Some(r) => Some(vault.load(&r)?),
        None => None,
    };

    Ok(ProviderHttpCtx {
        kind,
        base_url,
        timeout_secs,
        api_key,
    })
}

#[tauri::command]
pub fn model_list(
    state: State<'_, DbState>,
    provider_id: Option<String>,
) -> AppResult<Vec<Model>> {
    state.with_conn(|conn| {
        let sql = if provider_id.is_some() {
            "SELECT id, provider_id, model_id, display_name, caps_json FROM models WHERE provider_id = ?1 ORDER BY model_id"
        } else {
            "SELECT id, provider_id, model_id, display_name, caps_json FROM models ORDER BY provider_id, model_id"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = if let Some(ref pid) = provider_id {
            stmt.query_map(params![pid], map_model)
                .map_err(|e| AppError::db(e.to_string()))?
        } else {
            stmt.query_map([], map_model)
                .map_err(|e| AppError::db(e.to_string()))?
        };
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub async fn model_refresh(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    provider_id: String,
) -> AppResult<Vec<Model>> {
    let ctx = load_provider_http_ctx(&state, &vault, &provider_id)?;
    let remote = providers::list_remote_models(
        &ctx.kind,
        &ctx.base_url,
        ctx.api_key.as_ref(),
        ctx.timeout_secs,
    )
    .await?;

    state.with_conn_mut(|conn| {
        let tx = conn
            .transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute(
            "DELETE FROM models WHERE provider_id = ?1",
            params![provider_id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;

        for m in &remote {
            let row_id = new_id();
            tx.execute(
                "INSERT INTO models (id, provider_id, model_id, display_name, caps_json) VALUES (?1, ?2, ?3, ?4, NULL)",
                params![row_id, provider_id, m.model_id, m.display_name],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })?;

    model_list_inner(&state, Some(provider_id))
}

fn model_list_inner(state: &DbState, provider_id: Option<String>) -> AppResult<Vec<Model>> {
    state.with_conn(|conn| {
        let sql = if provider_id.is_some() {
            "SELECT id, provider_id, model_id, display_name, caps_json FROM models WHERE provider_id = ?1 ORDER BY model_id"
        } else {
            "SELECT id, provider_id, model_id, display_name, caps_json FROM models ORDER BY provider_id, model_id"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = if let Some(ref pid) = provider_id {
            stmt.query_map(params![pid], map_model)
                .map_err(|e| AppError::db(e.to_string()))?
        } else {
            stmt.query_map([], map_model)
                .map_err(|e| AppError::db(e.to_string()))?
        };
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}
