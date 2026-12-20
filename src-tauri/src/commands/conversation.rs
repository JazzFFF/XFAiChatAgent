//! Conversation + folder CRUD and search (REQ-004 / REQ-005).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Deserializer, Serialize};
use tauri::State;

/// Distinguish omitted vs JSON `null` for optional clearable fields.
fn deser_double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Some(Option::deserialize(deserializer)?))
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderCreate {
    pub name: String,
    pub parent_id: Option<String>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderUpdate {
    pub id: String,
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub parent_id: Option<Option<String>>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub folder_id: Option<String>,
    pub model_ref: Option<String>,
    pub character_id: Option<String>,
    pub system_prompt: Option<String>,
    pub params_json: Option<String>,
    pub pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub tags: Vec<crate::commands::tag::Tag>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub active_leaf_id: Option<String>,
    #[serde(default)]
    pub summary_instruction: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationCreate {
    pub title: Option<String>,
    pub folder_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationUpdate {
    pub id: String,
    pub title: Option<String>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub folder_id: Option<Option<String>>,
    pub pinned: Option<bool>,
    pub model_ref: Option<String>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub character_id: Option<Option<String>>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub system_prompt: Option<Option<String>>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub params_json: Option<Option<String>>,
    #[serde(default, deserialize_with = "deser_double_option")]
    pub summary_instruction: Option<Option<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationListQuery {
    pub q: Option<String>,
    pub folder_id: Option<String>,
    pub tag_id: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPage {
    pub items: Vec<Conversation>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

fn map_folder(row: &rusqlite::Row<'_>) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get(0)?,
        name: row.get(1)?,
        parent_id: row.get(2)?,
        sort_order: row.get(3)?,
    })
}

fn map_conversation(row: &rusqlite::Row<'_>) -> rusqlite::Result<Conversation> {
    let pinned: i64 = row.get(7)?;
    Ok(Conversation {
        id: row.get(0)?,
        title: row.get(1)?,
        folder_id: row.get(2)?,
        model_ref: row.get(3)?,
        character_id: row.get(4)?,
        system_prompt: row.get(5)?,
        params_json: row.get(6)?,
        pinned: pinned != 0,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        tags: Vec::new(),
        summary: row.get(10)?,
        active_leaf_id: row.get(11)?,
        summary_instruction: row.get(12)?,
    })
}

const CONV_COLS: &str = "id, title, folder_id, model_ref, character_id, system_prompt, params_json, pinned, created_at, updated_at, summary, active_leaf_id, summary_instruction";

#[tauri::command]
pub fn folder_list(state: State<'_, DbState>) -> AppResult<Vec<Folder>> {
    state.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, parent_id, sort_order FROM folders ORDER BY sort_order, name",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], map_folder)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn folder_create(state: State<'_, DbState>, input: FolderCreate) -> AppResult<Folder> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("folder name must not be empty"));
    }
    let id = new_id();
    let sort = input.sort_order.unwrap_or(0);
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO folders (id, name, parent_id, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![id, name, input.parent_id, sort],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(Folder {
            id,
            name: name.to_string(),
            parent_id: input.parent_id,
            sort_order: sort,
        })
    })
}

#[tauri::command]
pub fn folder_update(state: State<'_, DbState>, input: FolderUpdate) -> AppResult<Folder> {
    state.with_conn(|conn| {
        let existing: Option<Folder> = conn
            .query_row(
                "SELECT id, name, parent_id, sort_order FROM folders WHERE id = ?1",
                params![input.id],
                map_folder,
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut folder = existing.ok_or_else(|| AppError::not_found("folder not found"))?;
        if let Some(name) = input.name {
            let n = name.trim();
            if n.is_empty() {
                return Err(AppError::validation("folder name must not be empty"));
            }
            folder.name = n.to_string();
        }
        if let Some(parent) = input.parent_id {
            folder.parent_id = parent;
        }
        if let Some(sort) = input.sort_order {
            folder.sort_order = sort;
        }
        conn.execute(
            "UPDATE folders SET name = ?1, parent_id = ?2, sort_order = ?3 WHERE id = ?4",
            params![folder.name, folder.parent_id, folder.sort_order, folder.id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(folder)
    })
}

#[tauri::command]
pub fn folder_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    state.with_conn_mut(|conn| {
        let tx = conn
            .transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute(
            "UPDATE conversations SET folder_id = NULL WHERE folder_id = ?1",
            params![id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        let n = tx
            .execute("DELETE FROM folders WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("folder not found"));
        }
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

#[tauri::command]
pub fn conversation_list(
    state: State<'_, DbState>,
    query: ConversationListQuery,
) -> AppResult<ConversationPage> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let offset = ((page - 1) * page_size) as i64;
    let limit = page_size as i64;
    let q = query
        .q
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    state.with_conn(|conn| {
        let mut where_parts: Vec<String> = Vec::new();
        let mut params_vec: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

        if let Some(ref folder_id) = query.folder_id {
            where_parts.push("c.folder_id = ?".into());
            params_vec.push(Box::new(folder_id.clone()));
        }
        if let Some(ref tag_id) = query.tag_id {
            where_parts.push(
                "EXISTS (SELECT 1 FROM conversation_tags ct WHERE ct.conversation_id = c.id AND ct.tag_id = ?)"
                    .into(),
            );
            params_vec.push(Box::new(tag_id.clone()));
        }
        if let Some(ref q) = q {
            let like = format!("%{q}%");
            where_parts.push(
                "(c.title LIKE ? OR EXISTS (SELECT 1 FROM messages m WHERE m.conversation_id = c.id AND m.content LIKE ?))"
                    .into(),
            );
            params_vec.push(Box::new(like.clone()));
            params_vec.push(Box::new(like));
        }

        let where_sql = if where_parts.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_parts.join(" AND "))
        };

        let count_sql = format!("SELECT COUNT(*) FROM conversations c {where_sql}");
        let mut count_stmt = conn
            .prepare(&count_sql)
            .map_err(|e| AppError::db(e.to_string()))?;
        let param_refs: Vec<&dyn rusqlite::types::ToSql> =
            params_vec.iter().map(|p| p.as_ref()).collect();
        let total: i64 = count_stmt
            .query_row(param_refs.as_slice(), |r| r.get(0))
            .map_err(|e| AppError::db(e.to_string()))?;

        let list_sql = format!(
            "SELECT {CONV_COLS} FROM conversations c {where_sql} ORDER BY c.pinned DESC, c.updated_at DESC LIMIT ? OFFSET ?"
        );
        let mut list_stmt = conn
            .prepare(&list_sql)
            .map_err(|e| AppError::db(e.to_string()))?;

        let mut all_params: Vec<Box<dyn rusqlite::types::ToSql>> = params_vec;
        all_params.push(Box::new(limit));
        all_params.push(Box::new(offset));
        let list_refs: Vec<&dyn rusqlite::types::ToSql> =
            all_params.iter().map(|p| p.as_ref()).collect();

        let rows = list_stmt
            .query_map(list_refs.as_slice(), map_conversation)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut items = Vec::new();
        for r in rows {
            let mut c = r.map_err(|e| AppError::db(e.to_string()))?;
            c.tags = crate::commands::tag::load_tags_for_conversation(conn, &c.id)?;
            items.push(c);
        }

        Ok(ConversationPage {
            items,
            total,
            page,
            page_size,
        })
    })
}

#[tauri::command]
pub fn conversation_get(state: State<'_, DbState>, id: String) -> AppResult<Conversation> {
    state.with_conn(|conn| {
        let mut c = conn
            .query_row(
                &format!("SELECT {CONV_COLS} FROM conversations WHERE id = ?1"),
                params![id],
                map_conversation,
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .ok_or_else(|| AppError::not_found("conversation not found"))?;
        c.tags = crate::commands::tag::load_tags_for_conversation(conn, &c.id)?;
        Ok(c)
    })
}

#[tauri::command]
pub fn conversation_create(
    state: State<'_, DbState>,
    input: ConversationCreate,
) -> AppResult<Conversation> {
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("New chat")
        .to_string();
    let id = new_id();
    let now = now_secs();
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO conversations (id, title, folder_id, model_ref, character_id, system_prompt, params_json, pinned, created_at, updated_at)
             VALUES (?1, ?2, ?3, NULL, NULL, NULL, NULL, 0, ?4, ?4)",
            params![id, title, input.folder_id, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(Conversation {
            id,
            title,
            folder_id: input.folder_id,
            model_ref: None,
            character_id: None,
            system_prompt: None,
            params_json: None,
            pinned: false,
            created_at: now.clone(),
            updated_at: now,
            tags: Vec::new(),
            summary: None,
            active_leaf_id: None,
            summary_instruction: None,
        })
    })
}

#[tauri::command]
pub fn conversation_update(
    state: State<'_, DbState>,
    input: ConversationUpdate,
) -> AppResult<Conversation> {
    state.with_conn(|conn| {
        let mut c = conn
            .query_row(
                &format!("SELECT {CONV_COLS} FROM conversations WHERE id = ?1"),
                params![input.id],
                map_conversation,
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .ok_or_else(|| AppError::not_found("conversation not found"))?;

        if let Some(title) = input.title {
            let t = title.trim();
            if t.is_empty() {
                return Err(AppError::validation("title must not be empty"));
            }
            c.title = t.to_string();
        }
        if let Some(folder) = input.folder_id {
            c.folder_id = folder;
        }
        if let Some(pinned) = input.pinned {
            c.pinned = pinned;
        }
        if let Some(model_ref) = input.model_ref {
            c.model_ref = Some(model_ref);
        }
        if let Some(character_id) = input.character_id {
            c.character_id = character_id;
        }
        if let Some(system_prompt) = input.system_prompt {
            c.system_prompt = system_prompt;
        }
        if let Some(params_json) = input.params_json {
            c.params_json = params_json;
        }
        if let Some(summary_instruction) = input.summary_instruction {
            c.summary_instruction = summary_instruction
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
        c.updated_at = now_secs();

        conn.execute(
            "UPDATE conversations SET title=?1, folder_id=?2, model_ref=?3, character_id=?4,
             system_prompt=?5, params_json=?6, pinned=?7, updated_at=?8, summary_instruction=?9 WHERE id=?10",
            params![
                c.title,
                c.folder_id,
                c.model_ref,
                c.character_id,
                c.system_prompt,
                c.params_json,
                if c.pinned { 1 } else { 0 },
                c.updated_at,
                c.summary_instruction,
                c.id,
            ],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        c.tags = crate::commands::tag::load_tags_for_conversation(conn, &c.id)?;
        Ok(c)
    })
}

#[tauri::command]
pub fn conversation_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    state.with_conn_mut(|conn| {
        let tx = conn
            .transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute("DELETE FROM messages WHERE conversation_id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        let n = tx
            .execute("DELETE FROM conversations WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("conversation not found"));
        }
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSetParams {
    pub id: String,
    pub params: serde_json::Value,
}

#[tauri::command]
pub fn conversation_set_params(
    state: State<'_, DbState>,
    input: ConversationSetParams,
) -> AppResult<Conversation> {
    let json = crate::commands::params::validate_params_json(&input.params)?;
    state.with_conn(|conn| {
        let mut c = conn
            .query_row(
                &format!("SELECT {CONV_COLS} FROM conversations WHERE id = ?1"),
                params![input.id],
                map_conversation,
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .ok_or_else(|| AppError::not_found("conversation not found"))?;
        c.params_json = Some(json);
        c.updated_at = now_secs();
        conn.execute(
            "UPDATE conversations SET params_json = ?1, updated_at = ?2 WHERE id = ?3",
            params![c.params_json, c.updated_at, c.id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(c)
    })
}
