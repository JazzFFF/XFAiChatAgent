//! AI character CRUD + bind to conversation (REQ-009).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: String,
    pub name: String,
    pub system_prompt: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterUpsert {
    pub id: Option<String>,
    pub name: String,
    pub system_prompt: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyCharacterInput {
    pub conversation_id: String,
    pub character_id: Option<String>,
}

fn map_character(row: &rusqlite::Row<'_>) -> rusqlite::Result<Character> {
    Ok(Character {
        id: row.get(0)?,
        name: row.get(1)?,
        system_prompt: row.get(2)?,
        updated_at: row.get(3)?,
    })
}

#[tauri::command]
pub fn character_list(state: State<'_, DbState>) -> AppResult<Vec<Character>> {
    state.with_conn(|conn| {
        let _ = crate::db::seed_builtin_prompts_and_characters(conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, name, system_prompt, updated_at FROM characters
                 ORDER BY name COLLATE NOCASE",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], map_character)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn character_upsert(
    state: State<'_, DbState>,
    input: CharacterUpsert,
) -> AppResult<Character> {
    let name = input.name.trim();
    let system_prompt = input.system_prompt.trim();
    if name.is_empty() {
        return Err(AppError::validation("name must not be empty"));
    }
    if system_prompt.is_empty() {
        return Err(AppError::validation("systemPrompt must not be empty"));
    }
    let now = now_secs();

    state.with_conn(|conn| {
        if let Some(ref id) = input.id {
            let exists: bool = conn
                .query_row(
                    "SELECT 1 FROM characters WHERE id = ?1",
                    params![id],
                    |_| Ok(true),
                )
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?
                .unwrap_or(false);
            if !exists {
                return Err(AppError::not_found("character not found"));
            }
            conn.execute(
                "UPDATE characters SET name=?1, system_prompt=?2, updated_at=?3 WHERE id=?4",
                params![name, system_prompt, now, id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            Ok(Character {
                id: id.clone(),
                name: name.to_string(),
                system_prompt: system_prompt.to_string(),
                updated_at: now,
            })
        } else {
            let id = new_id();
            conn.execute(
                "INSERT INTO characters (id, name, system_prompt, updated_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, system_prompt, now],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            Ok(Character {
                id,
                name: name.to_string(),
                system_prompt: system_prompt.to_string(),
                updated_at: now,
            })
        }
    })
}

#[tauri::command]
pub fn character_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    state.with_conn(|conn| {
        // Unbind from conversations; keep their system_prompt as-is (snapshot)
        conn.execute(
            "UPDATE conversations SET character_id = NULL WHERE character_id = ?1",
            params![id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        let n = conn
            .execute("DELETE FROM characters WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("character not found"));
        }
        Ok(())
    })
}

/// Bind character to conversation and inject system_prompt. `character_id: null` clears bind + system.
#[tauri::command]
pub fn conversation_apply_character(
    state: State<'_, DbState>,
    input: ApplyCharacterInput,
) -> AppResult<()> {
    state.with_conn(|conn| {
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM conversations WHERE id = ?1",
                params![input.conversation_id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false);
        if !exists {
            return Err(AppError::not_found("conversation not found"));
        }

        let now = now_secs();
        match input.character_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            None => {
                conn.execute(
                    "UPDATE conversations SET character_id = NULL, system_prompt = NULL, updated_at = ?1 WHERE id = ?2",
                    params![now, input.conversation_id],
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            }
            Some(cid) => {
                let sys: String = conn
                    .query_row(
                        "SELECT system_prompt FROM characters WHERE id = ?1",
                        params![cid],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(|e| AppError::db(e.to_string()))?
                    .ok_or_else(|| AppError::not_found("character not found"))?;
                conn.execute(
                    "UPDATE conversations SET character_id = ?1, system_prompt = ?2, updated_at = ?3 WHERE id = ?4",
                    params![cid, sys, now, input.conversation_id],
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            }
        }
        Ok(())
    })
}
