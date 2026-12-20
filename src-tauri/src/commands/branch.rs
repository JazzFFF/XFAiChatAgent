//! Conversation message branching helpers (P1.x / F-P1-01).

use crate::commands::message::{map_message, MessageDto, MSG_COLS};
use crate::commands::util::now_secs;
use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection, OptionalExtension};

/// After 004 migration: link linear NULL-parent messages into a chain; set active_leaf_id.
pub fn backfill_linear_parents(conn: &Connection) -> AppResult<()> {
    let conv_ids: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT id FROM conversations")
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| r.get(0))
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        out
    };

    for cid in conv_ids {
        let ids: Vec<String> = {
            let mut stmt = conn
                .prepare(
                    "SELECT id FROM messages WHERE conversation_id = ?1
                     ORDER BY created_at ASC, rowid ASC",
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            let rows = stmt
                .query_map(params![cid], |r| r.get(0))
                .map_err(|e| AppError::db(e.to_string()))?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| AppError::db(e.to_string()))?);
            }
            out
        };
        if ids.is_empty() {
            continue;
        }
        for i in 1..ids.len() {
            let parent_null: bool = conn
                .query_row(
                    "SELECT parent_id IS NULL FROM messages WHERE id = ?1",
                    params![ids[i]],
                    |r| r.get(0),
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            if parent_null {
                conn.execute(
                    "UPDATE messages SET parent_id = ?1 WHERE id = ?2 AND parent_id IS NULL",
                    params![ids[i - 1], ids[i]],
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            }
        }
        let leaf = ids.last().unwrap();
        conn.execute(
            "UPDATE conversations SET active_leaf_id = ?1
             WHERE id = ?2 AND (active_leaf_id IS NULL OR active_leaf_id = '')",
            params![leaf, cid],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    }
    Ok(())
}

pub fn get_active_leaf(conn: &Connection, conversation_id: &str) -> AppResult<Option<String>> {
    let leaf: Option<Option<String>> = conn
        .query_row(
            "SELECT active_leaf_id FROM conversations WHERE id = ?1",
            params![conversation_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    match leaf {
        None => Err(AppError::not_found("conversation not found")),
        Some(id) => Ok(id.filter(|s| !s.is_empty())),
    }
}

pub fn set_active_leaf(conn: &Connection, conversation_id: &str, leaf_id: &str) -> AppResult<()> {
    let ok: Option<String> = conn
        .query_row(
            "SELECT id FROM messages WHERE id = ?1 AND conversation_id = ?2",
            params![leaf_id, conversation_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    if ok.is_none() {
        return Err(AppError::validation(
            "leaf message not found in this conversation",
        ));
    }
    conn.execute(
        "UPDATE conversations SET active_leaf_id = ?1, updated_at = ?2 WHERE id = ?3",
        params![leaf_id, now_secs(), conversation_id],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    Ok(())
}

pub fn path_to_root(conn: &Connection, leaf_id: &str) -> AppResult<Vec<MessageDto>> {
    let mut chain = Vec::new();
    let mut cur: Option<String> = Some(leaf_id.to_string());
    let mut guard = 0usize;
    while let Some(id) = cur {
        if guard > 50_000 {
            break;
        }
        guard += 1;
        let row: Option<MessageDto> = conn
            .query_row(
                &format!("SELECT {MSG_COLS} FROM messages WHERE id = ?1"),
                params![id],
                map_message,
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let Some(msg) = row else {
            break;
        };
        cur = msg.parent_id.clone();
        chain.push(msg);
    }
    chain.reverse();
    Ok(chain)
}

pub fn latest_message_id(conn: &Connection, conversation_id: &str) -> AppResult<Option<String>> {
    conn.query_row(
        "SELECT id FROM messages WHERE conversation_id = ?1
         ORDER BY created_at DESC, rowid DESC LIMIT 1",
        params![conversation_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(|e| AppError::db(e.to_string()))
}

pub fn resolve_leaf(conn: &Connection, conversation_id: &str) -> AppResult<Option<String>> {
    if let Some(leaf) = get_active_leaf(conn, conversation_id)? {
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM messages WHERE id = ?1 AND conversation_id = ?2",
                params![leaf, conversation_id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false);
        if exists {
            return Ok(Some(leaf));
        }
    }
    latest_message_id(conn, conversation_id)
}

pub fn deepest_descendant(conn: &Connection, start_id: &str) -> AppResult<String> {
    let mut cur = start_id.to_string();
    let mut guard = 0usize;
    loop {
        if guard > 50_000 {
            break;
        }
        guard += 1;
        let child: Option<String> = conn
            .query_row(
                "SELECT id FROM messages WHERE parent_id = ?1
                 ORDER BY created_at DESC, rowid DESC LIMIT 1",
                params![cur],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        match child {
            Some(id) => cur = id,
            None => break,
        }
    }
    Ok(cur)
}

pub fn list_siblings(conn: &Connection, message_id: &str) -> AppResult<Vec<MessageDto>> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT conversation_id, parent_id FROM messages WHERE id = ?1",
            params![message_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?;
    let (conversation_id, parent_id) =
        row.ok_or_else(|| AppError::not_found("message not found"))?;

    let mut out = Vec::new();
    if let Some(p) = parent_id {
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {MSG_COLS} FROM messages WHERE parent_id = ?1
                 ORDER BY created_at ASC, rowid ASC"
            ))
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![p], map_message)
            .map_err(|e| AppError::db(e.to_string()))?;
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
    } else {
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {MSG_COLS} FROM messages
                 WHERE conversation_id = ?1 AND parent_id IS NULL
                 ORDER BY created_at ASC, rowid ASC"
            ))
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![conversation_id], map_message)
            .map_err(|e| AppError::db(e.to_string()))?;
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
    }
    Ok(out)
}

pub fn collect_subtree_ids(conn: &Connection, root_id: &str) -> AppResult<Vec<String>> {
    let mut out = vec![root_id.to_string()];
    let mut i = 0;
    while i < out.len() {
        let parent = out[i].clone();
        i += 1;
        let mut stmt = conn
            .prepare("SELECT id FROM messages WHERE parent_id = ?1")
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![parent], |r| r.get(0))
            .map_err(|e| AppError::db(e.to_string()))?;
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
    }
    Ok(out)
}
