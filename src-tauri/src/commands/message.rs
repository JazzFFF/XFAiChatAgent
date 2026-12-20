//! Message list / update / delete / linear resend (REQ-002 / 003 / 018).

use crate::commands::chat::{begin_assistant_reply, ChatRuntime, ChatStartResult};
use crate::commands::util::now_secs;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::vault::Vault;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MessageDto {
    pub id: String,
    pub conversation_id: String,
    pub role: String,
    pub content: String,
    pub parent_id: Option<String>,
    pub status: String,
    pub error_json: Option<String>,
    pub created_at: String,
}

pub(crate) fn map_message(row: &rusqlite::Row<'_>) -> rusqlite::Result<MessageDto> {
    Ok(MessageDto {
        id: row.get(0)?,
        conversation_id: row.get(1)?,
        role: row.get(2)?,
        content: row.get(3)?,
        parent_id: row.get(4)?,
        status: row.get(5)?,
        error_json: row.get(6)?,
        created_at: row.get(7)?,
    })
}

pub(crate) const MSG_COLS: &str =
    "id, conversation_id, role, content, parent_id, status, error_json, created_at";


#[tauri::command]
pub fn message_list(
    state: State<'_, DbState>,
    conversation_id: String,
    branch: Option<String>,
) -> AppResult<Vec<MessageDto>> {
    let mode = branch.unwrap_or_else(|| "active".into());

    state.with_conn(|conn| {
        if mode == "all" {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT {MSG_COLS} FROM messages WHERE conversation_id = ?1
                     ORDER BY created_at ASC, rowid ASC"
                ))
                .map_err(|e| AppError::db(e.to_string()))?;
            let rows = stmt
                .query_map(params![conversation_id], map_message)
                .map_err(|e| AppError::db(e.to_string()))?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| AppError::db(e.to_string()))?);
            }
            return Ok(out);
        }

        let leaf = crate::commands::branch::resolve_leaf(conn, &conversation_id)?;
        match leaf {
            Some(leaf_id) => crate::commands::branch::path_to_root(conn, &leaf_id),
            None => Ok(Vec::new()),
        }
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageUpdate {
    pub id: String,
    pub content: String,
}

#[tauri::command]
pub fn message_update(state: State<'_, DbState>, input: MessageUpdate) -> AppResult<MessageDto> {
    let content = input.content.trim();
    if content.is_empty() {
        return Err(AppError::validation("content must not be empty"));
    }
    state.with_conn(|conn| {
        let role: String = conn
            .query_row(
                "SELECT role FROM messages WHERE id = ?1",
                params![input.id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .ok_or_else(|| AppError::not_found("message not found"))?;
        if role != "user" && role != "assistant" {
            return Err(AppError::validation("only user/assistant messages can be edited"));
        }
        if role == "assistant" {
            let status: String = conn
                .query_row(
                    "SELECT status FROM messages WHERE id = ?1",
                    params![input.id],
                    |r| r.get(0),
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            if status == "streaming" {
                return Err(AppError::validation("cannot edit a streaming message"));
            }
        }
        conn.execute(
            "UPDATE messages SET content = ?1 WHERE id = ?2",
            params![content, input.id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        conn.query_row(
            &format!("SELECT {MSG_COLS} FROM messages WHERE id = ?1"),
            params![input.id],
            map_message,
        )
        .map_err(|e| AppError::db(e.to_string()))
    })
}

/// Delete a message and its subtree (branch-safe).
#[tauri::command]
pub fn message_delete(
    state: State<'_, DbState>,
    runtime: State<'_, ChatRuntime>,
    id: String,
) -> AppResult<()> {
    let (conversation_id, parent_id, subtree): (String, Option<String>, Vec<String>) =
        state.with_conn(|conn| {
            let row: Option<(String, Option<String>)> = conn
                .query_row(
                    "SELECT conversation_id, parent_id FROM messages WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?;
            let (conversation_id, parent_id) =
                row.ok_or_else(|| AppError::not_found("message not found"))?;
            let subtree = crate::commands::branch::collect_subtree_ids(conn, &id)?;
            Ok((conversation_id, parent_id, subtree))
        })?;

    runtime.cancel_many(&subtree);

    state.with_conn_mut(|conn| {
        let tx = conn
            .transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        for mid in subtree.iter().rev() {
            tx.execute("DELETE FROM messages WHERE id = ?1", params![mid])
                .map_err(|e| AppError::db(e.to_string()))?;
        }
        let leaf = crate::commands::branch::get_active_leaf(&tx, &conversation_id)?;
        if leaf.as_deref() == Some(&id) || leaf.as_ref().is_some_and(|l| subtree.contains(l)) {
            if let Some(p) = &parent_id {
                crate::commands::branch::set_active_leaf(&tx, &conversation_id, p)?;
            } else if let Some(latest) =
                crate::commands::branch::latest_message_id(&tx, &conversation_id)?
            {
                crate::commands::branch::set_active_leaf(&tx, &conversation_id, &latest)?;
            } else {
                tx.execute(
                    "UPDATE conversations SET active_leaf_id = NULL, updated_at = ?1 WHERE id = ?2",
                    params![now_secs(), conversation_id],
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            }
        }
        tx.execute(
            "UPDATE conversations SET updated_at = ?1 WHERE id = ?2",
            params![now_secs(), conversation_id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageResend {
    pub id: String,
    pub content: Option<String>,
    pub model_ref: Option<String>,
}

/// Branching resend: create sibling user message with content, then generate assistant.
#[tauri::command]
pub async fn message_resend(
    app: AppHandle,
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    runtime: State<'_, ChatRuntime>,
    input: MessageResend,
) -> AppResult<ChatStartResult> {
    let (conversation_id, parent_id, content) = state.with_conn(|conn| {
        let row: Option<(String, String, String, Option<String>)> = conn
            .query_row(
                "SELECT conversation_id, role, content, parent_id FROM messages WHERE id = ?1",
                params![input.id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let (conversation_id, role, old_content, parent_id) =
            row.ok_or_else(|| AppError::not_found("message not found"))?;
        if role != "user" {
            return Err(AppError::validation("only user messages can be resent"));
        }
        let content = match input
            .content
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(s) => s.to_string(),
            None => {
                let t = old_content.trim();
                if t.is_empty() {
                    return Err(AppError::validation("content must not be empty"));
                }
                t.to_string()
            }
        };
        Ok((conversation_id, parent_id, content))
    })?;

    let user_msg_id = crate::commands::util::new_id();
    let now = now_secs();
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, parent_id, status, error_json, created_at)
             VALUES (?1, ?2, 'user', ?3, ?4, 'complete', NULL, ?5)",
            params![user_msg_id, conversation_id, content, parent_id, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        crate::commands::branch::set_active_leaf(conn, &conversation_id, &user_msg_id)?;
        Ok(())
    })?;

    let assistant_msg_id = begin_assistant_reply(
        app,
        &state,
        &vault,
        &runtime,
        &conversation_id,
        &user_msg_id,
        input.model_ref.as_deref(),
    )?;

    Ok(ChatStartResult {
        user_msg_id,
        assistant_msg_id,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageBranchInput {
    pub message_id: String,
    pub content: String,
    pub model_ref: Option<String>,
}

/// Fork: new user message as child of `messageId`, then generate.
#[tauri::command]
pub async fn message_branch(
    app: AppHandle,
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    runtime: State<'_, ChatRuntime>,
    input: MessageBranchInput,
) -> AppResult<ChatStartResult> {
    let content = input.content.trim();
    if content.is_empty() {
        return Err(AppError::validation("content must not be empty"));
    }

    let conversation_id = state.with_conn(|conn| {
        let row: Option<String> = conn
            .query_row(
                "SELECT conversation_id FROM messages WHERE id = ?1",
                params![input.message_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        row.ok_or_else(|| AppError::not_found("message not found"))
    })?;

    let user_msg_id = crate::commands::util::new_id();
    let now = now_secs();
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, parent_id, status, error_json, created_at)
             VALUES (?1, ?2, 'user', ?3, ?4, 'complete', NULL, ?5)",
            params![
                user_msg_id,
                conversation_id,
                content,
                input.message_id,
                now
            ],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        crate::commands::branch::set_active_leaf(conn, &conversation_id, &user_msg_id)?;
        Ok(())
    })?;

    let assistant_msg_id = begin_assistant_reply(
        app,
        &state,
        &vault,
        &runtime,
        &conversation_id,
        &user_msg_id,
        input.model_ref.as_deref(),
    )?;

    Ok(ChatStartResult {
        user_msg_id,
        assistant_msg_id,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiblingInfo {
    pub siblings: Vec<MessageDto>,
    pub index: usize,
}

#[tauri::command]
pub fn message_siblings(
    state: State<'_, DbState>,
    message_id: String,
) -> AppResult<SiblingInfo> {
    state.with_conn(|conn| {
        let siblings = crate::commands::branch::list_siblings(conn, &message_id)?;
        let index = siblings
            .iter()
            .position(|m| m.id == message_id)
            .unwrap_or(0);
        Ok(SiblingInfo { siblings, index })
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetLeafInput {
    pub conversation_id: String,
    pub leaf_id: String,
}

#[tauri::command]
pub fn conversation_set_leaf(
    state: State<'_, DbState>,
    input: SetLeafInput,
) -> AppResult<()> {
    state.with_conn(|conn| {
        let deep = crate::commands::branch::deepest_descendant(conn, &input.leaf_id)?;
        crate::commands::branch::set_active_leaf(conn, &input.conversation_id, &deep)
    })
}
