//! Conversation tags (P1.0).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagUpsert {
    pub id: Option<String>,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationTagsSet {
    pub conversation_id: String,
    pub tag_ids: Vec<String>,
}

fn map_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        created_at: row.get(3)?,
    })
}

#[tauri::command]
pub fn tag_list(state: State<'_, DbState>) -> AppResult<Vec<Tag>> {
    state.with_conn(|conn| {
        let mut stmt = conn
            .prepare("SELECT id, name, color, created_at FROM tags ORDER BY name COLLATE NOCASE")
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], map_tag)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn tag_upsert(state: State<'_, DbState>, input: TagUpsert) -> AppResult<Tag> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("tag name must not be empty"));
    }
    let color = input
        .color
        .as_ref()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty());

    state.with_conn(|conn| {
        if let Some(ref id) = input.id {
            let exists: Option<String> = conn
                .query_row("SELECT id FROM tags WHERE id = ?1", params![id], |r| {
                    r.get(0)
                })
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?;
            if exists.is_none() {
                return Err(AppError::not_found("tag not found"));
            }
            conn.execute(
                "UPDATE tags SET name = ?1, color = ?2 WHERE id = ?3",
                params![name, color, id],
            )
            .map_err(|e| {
                if e.to_string().contains("UNIQUE") {
                    AppError::validation("tag name already exists")
                } else {
                    AppError::db(e.to_string())
                }
            })?;
            conn.query_row(
                "SELECT id, name, color, created_at FROM tags WHERE id = ?1",
                params![id],
                map_tag,
            )
            .map_err(|e| AppError::db(e.to_string()))
        } else {
            let id = new_id();
            let now = now_secs();
            conn.execute(
                "INSERT INTO tags (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, color, now],
            )
            .map_err(|e| {
                if e.to_string().contains("UNIQUE") {
                    AppError::validation("tag name already exists")
                } else {
                    AppError::db(e.to_string())
                }
            })?;
            Ok(Tag {
                id,
                name,
                color,
                created_at: now,
            })
        }
    })
}

#[tauri::command]
pub fn tag_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    state.with_conn(|conn| {
        let n = conn
            .execute("DELETE FROM tags WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("tag not found"));
        }
        Ok(())
    })
}

#[tauri::command]
pub fn conversation_tags_get(
    state: State<'_, DbState>,
    conversation_id: String,
) -> AppResult<Vec<Tag>> {
    state.with_conn(|conn| load_tags_for_conversation(conn, &conversation_id))
}

pub fn load_tags_for_conversation(
    conn: &rusqlite::Connection,
    conversation_id: &str,
) -> AppResult<Vec<Tag>> {
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.name, t.color, t.created_at
             FROM tags t
             INNER JOIN conversation_tags ct ON ct.tag_id = t.id
             WHERE ct.conversation_id = ?1
             ORDER BY t.name COLLATE NOCASE",
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    let rows = stmt
        .query_map(params![conversation_id], map_tag)
        .map_err(|e| AppError::db(e.to_string()))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| AppError::db(e.to_string()))?);
    }
    Ok(out)
}

#[tauri::command]
pub fn conversation_tags_set(
    state: State<'_, DbState>,
    input: ConversationTagsSet,
) -> AppResult<Vec<Tag>> {
    state.with_conn_mut(|conn| {
        let exists: Option<String> = conn
            .query_row(
                "SELECT id FROM conversations WHERE id = ?1",
                params![input.conversation_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        if exists.is_none() {
            return Err(AppError::not_found("conversation not found"));
        }

        let tx = conn
            .unchecked_transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute(
            "DELETE FROM conversation_tags WHERE conversation_id = ?1",
            params![input.conversation_id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;

        for tag_id in &input.tag_ids {
            let tag_ok: Option<String> = tx
                .query_row("SELECT id FROM tags WHERE id = ?1", params![tag_id], |r| {
                    r.get(0)
                })
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?;
            if tag_ok.is_none() {
                return Err(AppError::not_found(format!("tag not found: {tag_id}")));
            }
            tx.execute(
                "INSERT INTO conversation_tags (conversation_id, tag_id) VALUES (?1, ?2)",
                params![input.conversation_id, tag_id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;

        load_tags_for_conversation(conn, &input.conversation_id)
    })
}
