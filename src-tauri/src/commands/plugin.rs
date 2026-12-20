//! Plugin list / enable / import / conversation overrides (P1.x C / D06).

use crate::commands::util::now_secs;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::plugins;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub kind: String,
    pub config_json: Option<String>,
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSetEnabledInput {
    pub id: String,
    pub enabled: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginImportInput {
    /// Raw JSON object (or stringified object).
    pub json: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginDeleteInput {
    pub id: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPluginRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub source: String,
    pub global_enabled: bool,
    /// None = inherit global; Some = forced on/off for this conversation.
    pub override_enabled: Option<bool>,
    pub effective: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPluginsGetInput {
    pub conversation_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPluginOverrideItem {
    pub plugin_id: String,
    /// null / omitted = clear override (inherit global).
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPluginsSetInput {
    pub conversation_id: String,
    pub items: Vec<ConversationPluginOverrideItem>,
}

const BUILTIN_HTTP_CONFIG: &str =
    r#"{"allowlist":["api.github.com","httpbin.org"]}"#;

const ALLOWED_KINDS: &[&str] = &[
    "current_time",
    "http_get",
    "calc",
    "uuid_gen",
    "json_format",
    "web_search",
];

fn resolve_kind(kind: Option<&str>, id: &str) -> String {
    let k = kind.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(id);
    k.to_string()
}

/// Insert any missing built-in plugins (safe for existing DBs).
fn seed_builtins(conn: &rusqlite::Connection) -> AppResult<()> {
    let now = now_secs();
    let builtins: [(&str, &str, &str, Option<&str>); 6] = [
        ("current_time", "当前时间", "current_time", None),
        (
            "http_get",
            "HTTP GET（域名白名单）",
            "http_get",
            Some(BUILTIN_HTTP_CONFIG),
        ),
        ("calc", "计算器", "calc", None),
        ("uuid_gen", "生成 UUID", "uuid_gen", None),
        ("json_format", "JSON 格式化 / 压缩", "json_format", None),
        ("web_search", "网页搜索", "web_search", None),
    ];
    for (id, name, kind, cfg) in builtins {
        conn.execute(
            "INSERT OR IGNORE INTO plugins (id, name, enabled, config_json, source, created_at, kind)
             VALUES (?1, ?2, 0, ?3, 'builtin', ?4, ?5)",
            params![id, name, cfg, now, kind],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        // Keep built-in display names localized (safe overwrite for source=builtin only).
        let _ = conn.execute(
            "UPDATE plugins SET name = ?2, kind = COALESCE(NULLIF(TRIM(kind), ''), ?3)
             WHERE id = ?1 AND source = 'builtin'",
            params![id, name, kind],
        );
    }
    Ok(())
}

fn map_plugin(row: &rusqlite::Row<'_>) -> rusqlite::Result<Plugin> {
    let enabled: i64 = row.get(2)?;
    let id: String = row.get(0)?;
    let kind: Option<String> = row.get(6)?;
    let kind = resolve_kind(kind.as_deref(), &id);
    Ok(Plugin {
        id,
        name: row.get(1)?,
        enabled: enabled != 0,
        kind,
        config_json: row.get(3)?,
        source: row.get(4)?,
        created_at: row.get(5)?,
    })
}

const PLUGIN_SELECT: &str =
    "SELECT id, name, enabled, config_json, source, created_at, kind FROM plugins";

#[tauri::command]
pub fn plugin_list(state: State<'_, DbState>) -> AppResult<Vec<Plugin>> {
    state.with_conn(|conn| {
        seed_builtins(conn)?;
        let mut stmt = conn
            .prepare(&format!("{PLUGIN_SELECT} ORDER BY name ASC"))
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], map_plugin)
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn plugin_set_enabled(
    state: State<'_, DbState>,
    input: PluginSetEnabledInput,
) -> AppResult<Plugin> {
    let id = input.id.trim();
    if id.is_empty() {
        return Err(AppError::validation("plugin id required"));
    }
    state.with_conn(|conn| {
        seed_builtins(conn)?;
        let n = conn
            .execute(
                "UPDATE plugins SET enabled = ?1 WHERE id = ?2",
                params![if input.enabled { 1 } else { 0 }, id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("plugin not found"));
        }
        conn.query_row(
            &format!("{PLUGIN_SELECT} WHERE id = ?1"),
            params![id],
            map_plugin,
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?
        .ok_or_else(|| AppError::not_found("plugin not found"))
    })
}

#[tauri::command]
pub fn plugin_import_json(
    state: State<'_, DbState>,
    input: PluginImportInput,
) -> AppResult<Plugin> {
    let obj = match &input.json {
        Value::String(s) => serde_json::from_str::<Value>(s)
            .map_err(|e| AppError::parse(format!("plugin json: {e}")))?,
        other => other.clone(),
    };
    let id = obj
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if id.is_empty() || id.len() > 64 {
        return Err(AppError::validation("plugin id required (max 64 chars)"));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(AppError::validation(
            "plugin id must be alphanumeric / _ / -",
        ));
    }
    let name = obj
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&id)
        .trim()
        .to_string();
    let kind = obj
        .get("kind")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if !ALLOWED_KINDS.contains(&kind.as_str()) {
        return Err(AppError::validation(format!(
            "kind must be one of: {}",
            ALLOWED_KINDS.join(", ")
        )));
    }
    if plugins::tool_definition_for(&id, &kind).is_none() {
        return Err(AppError::validation(format!("unsupported kind `{kind}`")));
    }
    let enabled = obj
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let config_json = obj.get("config").map(|c| c.to_string());
    if kind == "http_get" {
        let allow = config_json
            .as_ref()
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
            .and_then(|v| {
                v.get("allowlist")
                    .and_then(|a| a.as_array())
                    .map(|a| !a.is_empty())
            })
            .unwrap_or(false);
        if !allow {
            return Err(AppError::validation(
                "http_get custom plugin requires config.allowlist (non-empty)",
            ));
        }
    }

    let now = now_secs();
    state.with_conn(|conn| {
        seed_builtins(conn)?;
        let existing: Option<String> = conn
            .query_row(
                "SELECT source FROM plugins WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        if let Some(src) = existing {
            if src == "builtin" {
                return Err(AppError::validation(
                    "cannot overwrite a built-in plugin id",
                ));
            }
            conn.execute(
                "UPDATE plugins SET name = ?2, enabled = ?3, config_json = ?4, kind = ?5
                 WHERE id = ?1 AND source = 'custom'",
                params![
                    id,
                    name,
                    if enabled { 1 } else { 0 },
                    config_json,
                    kind
                ],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        } else {
            conn.execute(
                "INSERT INTO plugins (id, name, enabled, config_json, source, created_at, kind)
                 VALUES (?1, ?2, ?3, ?4, 'custom', ?5, ?6)",
                params![
                    id,
                    name,
                    if enabled { 1 } else { 0 },
                    config_json,
                    now,
                    kind
                ],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        }
        conn.query_row(
            &format!("{PLUGIN_SELECT} WHERE id = ?1"),
            params![id],
            map_plugin,
        )
        .map_err(|e| AppError::db(e.to_string()))
    })
}

#[tauri::command]
pub fn plugin_delete(state: State<'_, DbState>, input: PluginDeleteInput) -> AppResult<()> {
    let id = input.id.trim();
    if id.is_empty() {
        return Err(AppError::validation("plugin id required"));
    }
    state.with_conn(|conn| {
        let n = conn
            .execute(
                "DELETE FROM plugins WHERE id = ?1 AND source = 'custom'",
                params![id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::validation(
                "only custom plugins can be deleted (or plugin not found)",
            ));
        }
        Ok(())
    })
}

#[tauri::command]
pub fn conversation_plugins_get(
    state: State<'_, DbState>,
    input: ConversationPluginsGetInput,
) -> AppResult<Vec<ConversationPluginRow>> {
    let cid = input.conversation_id.trim();
    if cid.is_empty() {
        return Err(AppError::validation("conversationId required"));
    }
    state.with_conn(|conn| {
        seed_builtins(conn)?;
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM conversations WHERE id = ?1",
                params![cid],
                |r| r.get(0),
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        if exists == 0 {
            return Err(AppError::not_found("conversation not found"));
        }
        let mut stmt = conn
            .prepare(
                "SELECT p.id, p.name, p.kind, p.source, p.enabled,
                        cp.enabled AS override_enabled
                 FROM plugins p
                 LEFT JOIN conversation_plugins cp
                   ON cp.plugin_id = p.id AND cp.conversation_id = ?1
                 ORDER BY p.name ASC",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![cid], |r| {
                let id: String = r.get(0)?;
                let kind: Option<String> = r.get(2)?;
                let global: i64 = r.get(4)?;
                let ov: Option<i64> = r.get(5)?;
                let global_enabled = global != 0;
                let override_enabled = ov.map(|v| v != 0);
                let effective = override_enabled.unwrap_or(global_enabled);
                Ok(ConversationPluginRow {
                    id: id.clone(),
                    name: r.get(1)?,
                    kind: resolve_kind(kind.as_deref(), &id),
                    source: r.get(3)?,
                    global_enabled,
                    override_enabled,
                    effective,
                })
            })
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn conversation_plugins_set(
    state: State<'_, DbState>,
    input: ConversationPluginsSetInput,
) -> AppResult<Vec<ConversationPluginRow>> {
    let cid = input.conversation_id.trim();
    if cid.is_empty() {
        return Err(AppError::validation("conversationId required"));
    }
    state.with_conn(|conn| {
        seed_builtins(conn)?;
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM conversations WHERE id = ?1",
                params![cid],
                |r| r.get(0),
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        if exists == 0 {
            return Err(AppError::not_found("conversation not found"));
        }
        for item in &input.items {
            let pid = item.plugin_id.trim();
            if pid.is_empty() {
                continue;
            }
            let plug_exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM plugins WHERE id = ?1",
                    params![pid],
                    |r| r.get(0),
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            if plug_exists == 0 {
                return Err(AppError::not_found(format!("plugin not found: {pid}")));
            }
            match item.enabled {
                None => {
                    conn.execute(
                        "DELETE FROM conversation_plugins
                         WHERE conversation_id = ?1 AND plugin_id = ?2",
                        params![cid, pid],
                    )
                    .map_err(|e| AppError::db(e.to_string()))?;
                }
                Some(en) => {
                    conn.execute(
                        "INSERT INTO conversation_plugins (conversation_id, plugin_id, enabled)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT(conversation_id, plugin_id) DO UPDATE SET enabled = excluded.enabled",
                        params![cid, pid, if en { 1 } else { 0 }],
                    )
                    .map_err(|e| AppError::db(e.to_string()))?;
                }
            }
        }
        Ok(())
    })?;
    conversation_plugins_get(
        state,
        ConversationPluginsGetInput {
            conversation_id: cid.to_string(),
        },
    )
}

/// Enabled plugins for chat tools: respects conversation overrides when `conversation_id` is set.
/// Returns `(plugin_id, kind, config_json)`.
pub fn list_enabled_tools(
    conn: &rusqlite::Connection,
    conversation_id: Option<&str>,
) -> AppResult<Vec<(String, String, Option<String>)>> {
    let _ = seed_builtins(conn);
    let cid = conversation_id.map(str::trim).filter(|s| !s.is_empty());
    let mut out = Vec::new();
    if let Some(cid) = cid {
        let mut stmt = conn
            .prepare(
                "SELECT p.id, p.kind, p.config_json, p.enabled, cp.enabled
                 FROM plugins p
                 LEFT JOIN conversation_plugins cp
                   ON cp.plugin_id = p.id AND cp.conversation_id = ?1",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![cid], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })
            .map_err(|e| AppError::db(e.to_string()))?;
        for r in rows {
            let (id, kind, cfg, global, ov) = r.map_err(|e| AppError::db(e.to_string()))?;
            let effective = ov.map(|v| v != 0).unwrap_or(global != 0);
            if !effective {
                continue;
            }
            let kind = resolve_kind(kind.as_deref(), &id);
            if plugins::tool_definition_for(&id, &kind).is_some() {
                out.push((id, kind, cfg));
            }
        }
    } else {
        let mut stmt = conn
            .prepare("SELECT id, kind, config_json FROM plugins WHERE enabled = 1")
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|e| AppError::db(e.to_string()))?;
        for r in rows {
            let (id, kind, cfg) = r.map_err(|e| AppError::db(e.to_string()))?;
            let kind = resolve_kind(kind.as_deref(), &id);
            if plugins::tool_definition_for(&id, &kind).is_some() {
                out.push((id, kind, cfg));
            }
        }
    }
    Ok(out)
}
