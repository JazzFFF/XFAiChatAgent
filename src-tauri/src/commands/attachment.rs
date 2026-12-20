//! Chat attachments (P1.x / F-P1-03 documents).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

const MAX_BYTES: u64 = 4 * 1024 * 1024; // 4 MiB (images)
const MAX_EXTRACT_CHARS: usize = 24_000;
const MAX_IMAGE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentDto {
    pub id: String,
    pub conversation_id: String,
    pub message_id: Option<String>,
    pub file_name: String,
    pub mime: Option<String>,
    pub size_bytes: i64,
    pub text_extract: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentAddInput {
    pub conversation_id: String,
    pub path: Option<String>,
}

fn map_att(row: &rusqlite::Row<'_>) -> rusqlite::Result<AttachmentDto> {
    Ok(AttachmentDto {
        id: row.get(0)?,
        conversation_id: row.get(1)?,
        message_id: row.get(2)?,
        file_name: row.get(3)?,
        mime: row.get(4)?,
        size_bytes: row.get(5)?,
        text_extract: row.get(6)?,
        created_at: row.get(7)?,
    })
}

fn extract_text(path: &Path, mime_hint: &str) -> Option<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let textual = matches!(
        ext.as_str(),
        "txt" | "md" | "markdown" | "json" | "csv" | "log" | "rs" | "ts" | "tsx" | "js" | "py" | "toml" | "yaml" | "yml" | "html" | "css"
    ) || mime_hint.starts_with("text/");
    if !textual {
        return None;
    }
    let raw = std::fs::read_to_string(path).ok()?;
    let clipped: String = raw.chars().take(MAX_EXTRACT_CHARS).collect();
    Some(clipped)
}

#[tauri::command]
pub fn attachment_add(
    app: AppHandle,
    state: State<'_, DbState>,
    input: AttachmentAddInput,
) -> AppResult<AttachmentDto> {
    let src = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let picked = app
            .dialog()
            .file()
            .add_filter("Documents", &["txt", "md", "json", "csv", "log"])
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
            .add_filter("All", &["*"])
            .blocking_pick_file();
        match picked {
            Some(fp) => fp
                .into_path()
                .map_err(|e| AppError::io(format!("resolve path: {e}")))?,
            None => return Err(AppError::cancelled("attachment cancelled")),
        }
    };

    if !src.is_file() {
        return Err(AppError::not_found("file not found"));
    }
    let meta = std::fs::metadata(&src).map_err(AppError::from)?;
    if meta.len() > MAX_BYTES {
        return Err(AppError::validation(format!(
            "file too large (max {} bytes)",
            MAX_BYTES
        )));
    }

    let exists: bool = state.with_conn(|conn| {
        Ok(conn
            .query_row(
                "SELECT 1 FROM conversations WHERE id = ?1",
                params![input.conversation_id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false))
    })?;
    if !exists {
        return Err(AppError::not_found("conversation not found"));
    }

    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let mime: Option<String> = match src.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "txt" | "log" => Some("text/plain".to_string()),
        "md" | "markdown" => Some("text/markdown".to_string()),
        "json" => Some("application/json".to_string()),
        "csv" => Some("text/csv".to_string()),
        "png" => Some("image/png".to_string()),
        "jpg" | "jpeg" => Some("image/jpeg".to_string()),
        "webp" => Some("image/webp".to_string()),
        "gif" => Some("image/gif".to_string()),
        _ => None,
    };
    let is_image = mime.as_deref().is_some_and(|m| m.starts_with("image/"));
    if is_image && meta.len() > MAX_IMAGE_BYTES {
        return Err(AppError::validation(format!(
            "image too large (max {} bytes)",
            MAX_IMAGE_BYTES
        )));
    }
    let text_extract = if is_image {
        Some(format!("[Image attached: {file_name}]"))
    } else {
        extract_text(&src, mime.as_deref().unwrap_or(""))
    };

    let att_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::io(format!("app_data_dir: {e}")))?
        .join("attachments")
        .join(&input.conversation_id);
    std::fs::create_dir_all(&att_dir).map_err(AppError::from)?;

    let id = new_id();
    let dest = att_dir.join(format!("{id}_{file_name}"));
    std::fs::copy(&src, &dest).map_err(AppError::from)?;

    let now = now_secs();
    let size_bytes = meta.len() as i64;
    let storage_path = dest.display().to_string();

    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO attachments
             (id, conversation_id, message_id, file_name, mime, size_bytes, storage_path, text_extract, created_at)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                input.conversation_id,
                file_name,
                mime,
                size_bytes,
                storage_path,
                text_extract,
                now
            ],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        conn.query_row(
            "SELECT id, conversation_id, message_id, file_name, mime, size_bytes, text_extract, created_at
             FROM attachments WHERE id = ?1",
            params![id],
            map_att,
        )
        .map_err(|e| AppError::db(e.to_string()))
    })
}

#[tauri::command]
pub fn attachment_list(
    state: State<'_, DbState>,
    conversation_id: String,
) -> AppResult<Vec<AttachmentDto>> {
    state.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, conversation_id, message_id, file_name, mime, size_bytes, text_extract, created_at
                 FROM attachments WHERE conversation_id = ?1
                 ORDER BY created_at ASC, rowid ASC",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![conversation_id], map_att)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn attachment_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    let path: Option<String> = state.with_conn(|conn| {
        conn.query_row(
            "SELECT storage_path FROM attachments WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))
    })?;
    let Some(storage_path) = path else {
        return Err(AppError::not_found("attachment not found"));
    };
    state.with_conn(|conn| {
        conn.execute("DELETE FROM attachments WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })?;
    let _ = std::fs::remove_file(storage_path);
    Ok(())
}

/// Pending attachment extracts for a conversation (not yet bound to a message).
pub fn pending_extracts(conn: &rusqlite::Connection, conversation_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn
        .prepare(
            "SELECT file_name, text_extract, mime FROM attachments
             WHERE conversation_id = ?1 AND message_id IS NULL AND text_extract IS NOT NULL
             ORDER BY created_at ASC",
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    let rows = stmt
        .query_map(params![conversation_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(|e| AppError::db(e.to_string()))?;
    let mut out = Vec::new();
    for r in rows {
        let (name, text, mime) = r.map_err(|e| AppError::db(e.to_string()))?;
        if mime.as_deref().is_some_and(|m| m.starts_with("image/")) {
            continue; // images go via pending_images multimodal parts
        }
        out.push(format!("[Attachment: {name}]\n{text}"));
    }
    Ok(out)
}

/// Returns (mime, data_url) for pending image attachments.
pub fn pending_images(
    conn: &rusqlite::Connection,
    conversation_id: &str,
) -> AppResult<Vec<(String, String)>> {
    let mut stmt = conn
        .prepare(
            "SELECT mime, storage_path FROM attachments
             WHERE conversation_id = ?1 AND message_id IS NULL
               AND mime IS NOT NULL AND mime LIKE 'image/%'
             ORDER BY created_at ASC",
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    let rows = stmt
        .query_map(params![conversation_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(|e| AppError::db(e.to_string()))?;
    let mut out = Vec::new();
    for r in rows {
        let (mime, path) = r.map_err(|e| AppError::db(e.to_string()))?;
        let bytes = std::fs::read(&path).map_err(AppError::from)?;
        let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes);
        let url = format!("data:{mime};base64,{b64}");
        out.push((mime, url));
    }
    Ok(out)
}

pub fn bind_pending_to_message(
    conn: &rusqlite::Connection,
    conversation_id: &str,
    message_id: &str,
) -> AppResult<()> {
    conn.execute(
        "UPDATE attachments SET message_id = ?1
         WHERE conversation_id = ?2 AND message_id IS NULL",
        params![message_id, conversation_id],
    )
    .map_err(|e| AppError::db(e.to_string()))?;
    Ok(())
}
