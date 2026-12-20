//! Prompt library CRUD + template variables (REQ-009).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use tauri::State;

/// `{{var_name}}` — letters, digits, underscore; optional inner spaces.
fn extract_var_names(body: &str) -> Vec<String> {
    let mut names = BTreeSet::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            if let Some(end) = body[i + 2..].find("}}") {
                let inner = body[i + 2..i + 2 + end].trim();
                if !inner.is_empty()
                    && inner
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    names.insert(inner.to_string());
                }
                i += 2 + end + 2;
                continue;
            }
        }
        i += 1;
    }
    names.into_iter().collect()
}

pub fn render_template(body: &str, values: &HashMap<String, String>) -> AppResult<String> {
    let required = extract_var_names(body);
    let mut missing = Vec::new();
    for name in &required {
        match values.get(name) {
            Some(v) if !v.trim().is_empty() => {}
            _ => missing.push(name.clone()),
        }
    }
    if !missing.is_empty() {
        return Err(AppError::validation(format!(
            "missing template variables: {}",
            missing.join(", ")
        )));
    }

    let mut out = body.to_string();
    for name in &required {
        let val = values.get(name).map(|s| s.as_str()).unwrap_or("");
        // Replace both {{name}} and {{ name }}
        let patterns = [format!("{{{{{name}}}}}"), format!("{{{{ {name} }}}}")];
        for p in patterns {
            out = out.replace(&p, val);
        }
    }
    Ok(out)
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub id: String,
    pub title: String,
    pub category: Option<String>,
    pub body: String,
    pub variables: Vec<String>,
    pub updated_at: String,
    pub recommended_character_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptUpsert {
    pub id: Option<String>,
    pub title: String,
    pub category: Option<String>,
    pub body: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptRenderInput {
    pub id: String,
    pub values: HashMap<String, String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptRenderResult {
    pub body: String,
    pub variables: Vec<String>,
}

fn map_prompt(row: &rusqlite::Row<'_>) -> rusqlite::Result<(Prompt, Option<String>)> {
    let body: String = row.get(3)?;
    let variables_json: Option<String> = row.get(4)?;
    let variables = if let Some(ref j) = variables_json {
        serde_json::from_str(j).unwrap_or_else(|_| extract_var_names(&body))
    } else {
        extract_var_names(&body)
    };
    Ok((
        Prompt {
            id: row.get(0)?,
            title: row.get(1)?,
            category: row.get(2)?,
            body,
            variables,
            updated_at: row.get(5)?,
            recommended_character_id: row.get(6)?,
        },
        variables_json,
    ))
}

fn to_prompt(row: &rusqlite::Row<'_>) -> rusqlite::Result<Prompt> {
    map_prompt(row).map(|(p, _)| p)
}

#[tauri::command]
pub fn prompt_list(
    state: State<'_, DbState>,
    category: Option<String>,
) -> AppResult<Vec<Prompt>> {
    state.with_conn(|conn| {
        let _ = crate::db::seed_builtin_prompts_and_characters(conn);
        let sql = if category.is_some() {
            "SELECT id, title, category, body, variables_json, updated_at, recommended_character_id FROM prompts
             WHERE category = ?1 ORDER BY title COLLATE NOCASE"
        } else {
            "SELECT id, title, category, body, variables_json, updated_at, recommended_character_id FROM prompts
             ORDER BY category COLLATE NOCASE, title COLLATE NOCASE"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = if let Some(ref c) = category {
            stmt.query_map(params![c], to_prompt)
                .map_err(|e| AppError::db(e.to_string()))?
        } else {
            stmt.query_map([], to_prompt)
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
pub fn prompt_categories(state: State<'_, DbState>) -> AppResult<Vec<String>> {
    state.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT DISTINCT category FROM prompts
                 WHERE category IS NOT NULL AND TRIM(category) != ''
                 ORDER BY category COLLATE NOCASE",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn prompt_upsert(state: State<'_, DbState>, input: PromptUpsert) -> AppResult<Prompt> {
    let title = input.title.trim();
    let body = input.body.trim();
    if title.is_empty() {
        return Err(AppError::validation("title must not be empty"));
    }
    if body.is_empty() {
        return Err(AppError::validation("body must not be empty"));
    }
    let category = input
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let variables = extract_var_names(body);
    let variables_json =
        serde_json::to_string(&variables).map_err(|e| AppError::internal(e.to_string()))?;
    let now = now_secs();

    state.with_conn(|conn| {
        if let Some(ref id) = input.id {
            let exists: bool = conn
                .query_row("SELECT 1 FROM prompts WHERE id = ?1", params![id], |_| {
                    Ok(true)
                })
                .optional()
                .map_err(|e| AppError::db(e.to_string()))?
                .unwrap_or(false);
            if !exists {
                return Err(AppError::not_found("prompt not found"));
            }
            conn.execute(
                "UPDATE prompts SET title=?1, category=?2, body=?3, variables_json=?4, updated_at=?5 WHERE id=?6",
                params![title, category, body, variables_json, now, id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            Ok(Prompt {
                id: id.clone(),
                title: title.to_string(),
                category,
                body: body.to_string(),
                variables,
                updated_at: now,
                recommended_character_id: conn
                    .query_row(
                        "SELECT recommended_character_id FROM prompts WHERE id = ?1",
                        params![id],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(|e| AppError::db(e.to_string()))?
                    .flatten(),
            })
        } else {
            let id = new_id();
            conn.execute(
                "INSERT INTO prompts (id, title, category, body, variables_json, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, title, category, body, variables_json, now],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
            Ok(Prompt {
                id,
                title: title.to_string(),
                category,
                body: body.to_string(),
                variables,
                updated_at: now,
                recommended_character_id: None,
            })
        }
    })
}

#[tauri::command]
pub fn prompt_delete(state: State<'_, DbState>, id: String) -> AppResult<()> {
    state.with_conn(|conn| {
        let n = conn
            .execute("DELETE FROM prompts WHERE id = ?1", params![id])
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("prompt not found"));
        }
        Ok(())
    })
}

/// Clear category on all prompts in that category (category itself is virtual).
#[tauri::command]
pub fn prompt_delete_category(state: State<'_, DbState>, category: String) -> AppResult<u64> {
    let cat = category.trim();
    if cat.is_empty() {
        return Err(AppError::validation("category must not be empty"));
    }
    state.with_conn(|conn| {
        let n = conn
            .execute(
                "UPDATE prompts SET category = NULL, updated_at = ?1 WHERE category = ?2",
                params![now_secs(), cat],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(n as u64)
    })
}

#[tauri::command]
pub fn prompt_render(
    state: State<'_, DbState>,
    input: PromptRenderInput,
) -> AppResult<PromptRenderResult> {
    let (body, variables) = state.with_conn(|conn| {
        let row: Option<(String, Option<String>)> = conn
            .query_row(
                "SELECT body, variables_json FROM prompts WHERE id = ?1",
                params![input.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let (body, variables_json) =
            row.ok_or_else(|| AppError::not_found("prompt not found"))?;
        let variables = if let Some(ref j) = variables_json {
            serde_json::from_str(j).unwrap_or_else(|_| extract_var_names(&body))
        } else {
            extract_var_names(&body)
        };
        Ok((body, variables))
    })?;

    let rendered = render_template(&body, &input.values)?;
    Ok(PromptRenderResult {
        body: rendered,
        variables,
    })
}
