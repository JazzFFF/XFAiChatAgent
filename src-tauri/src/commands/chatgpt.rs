//! Import ChatGPT data-export conversations (P1.0 / F-P1-02).
//! Prefer `import_history` for multi-source; this remains for compatibility.

use crate::commands::export::{ExportDoc, ExportMessage, EXPORT_FORMAT_ID};
use crate::commands::history_import::{import_history_path, HistoryImportResult};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGptImportInput {
    pub path: Option<String>,
}

pub type ChatGptImportResult = HistoryImportResult;

#[tauri::command]
pub fn import_chatgpt(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ChatGptImportInput,
) -> AppResult<ChatGptImportResult> {
    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let picked = app
            .dialog()
            .file()
            .add_filter("ChatGPT export", &["json", "zip"])
            .add_filter("JSON", &["json"])
            .add_filter("ZIP", &["zip"])
            .blocking_pick_file();
        match picked {
            Some(fp) => fp
                .into_path()
                .map_err(|e| AppError::io(format!("resolve path: {e}")))?,
            None => return Err(AppError::cancelled("import cancelled")),
        }
    };

    let r = import_history_path(&state, &path, "chatgpt")?;
    if r.detected_format != "chatgpt" {
        return Err(AppError::parse(
            "no ChatGPT conversations found (expected mapping or conversations array)",
        ));
    }
    Ok(r)
}

pub(crate) fn parse_chatgpt_value(v: &Value) -> AppResult<Vec<ExportDoc>> {
    if let Some(arr) = v.as_array() {
        let mut out = Vec::new();
        for item in arr {
            if let Some(doc) = chatgpt_conversation_to_doc(item)? {
                out.push(doc);
            }
        }
        return Ok(out);
    }

    if v.get("mapping").is_some() {
        return Ok(chatgpt_conversation_to_doc(v)?.into_iter().collect());
    }

    if let Some(arr) = v.get("conversations").and_then(|x| x.as_array()) {
        let mut out = Vec::new();
        for item in arr {
            if let Some(doc) = chatgpt_conversation_to_doc(item)? {
                out.push(doc);
            }
        }
        return Ok(out);
    }

    Ok(vec![])
}

fn chatgpt_conversation_to_doc(v: &Value) -> AppResult<Option<ExportDoc>> {
    let mapping = match v.get("mapping").and_then(|m| m.as_object()) {
        Some(m) => m,
        None => return Ok(None),
    };

    let title = v
        .get("title")
        .and_then(|t| t.as_str())
        .unwrap_or("ChatGPT import")
        .trim()
        .to_string();
    let title = if title.is_empty() {
        "ChatGPT import".into()
    } else {
        title
    };

    let mut node_id = v
        .get("current_node")
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
        .or_else(|| mapping.keys().next().cloned());

    let mut chain: Vec<String> = Vec::new();
    let mut guard = 0usize;
    while let Some(id) = node_id {
        if guard > 50_000 {
            break;
        }
        guard += 1;
        chain.push(id.clone());
        let parent = mapping
            .get(&id)
            .and_then(|n| n.get("parent"))
            .and_then(|p| p.as_str())
            .map(|s| s.to_string());
        node_id = parent.filter(|p| !p.is_empty() && p != "client-created-root");
        if let Some(ref p) = node_id {
            if !mapping.contains_key(p) {
                break;
            }
        }
    }
    chain.reverse();

    let mut system_prompt: Option<String> = None;
    let mut messages: Vec<ExportMessage> = Vec::new();

    for id in chain {
        let Some(node) = mapping.get(&id) else {
            continue;
        };
        let Some(msg) = node.get("message") else {
            continue;
        };
        if msg.is_null() {
            continue;
        }
        let role = msg
            .get("author")
            .and_then(|a| a.get("role"))
            .and_then(|r| r.as_str())
            .unwrap_or("");
        let role = match role {
            "user" => "user",
            "assistant" => "assistant",
            "system" => "system",
            _ => continue,
        };
        let content = extract_parts_text(msg.get("content"));
        if content.trim().is_empty() {
            continue;
        }
        let created_at = msg
            .get("create_time")
            .and_then(|t| t.as_f64())
            .map(|t| (t as u64).to_string());

        if role == "system" {
            if system_prompt.is_none() {
                system_prompt = Some(content);
            }
            continue;
        }
        messages.push(ExportMessage {
            role: role.into(),
            content,
            status: Some("complete".into()),
            created_at,
        });
    }

    if messages.is_empty() {
        return Ok(None);
    }

    Ok(Some(ExportDoc {
        format: EXPORT_FORMAT_ID.into(),
        title,
        system_prompt,
        model_ref: None,
        params_json: None,
        messages,
    }))
}

fn extract_parts_text(content: Option<&Value>) -> String {
    let Some(content) = content else {
        return String::new();
    };
    if let Some(s) = content.as_str() {
        return s.to_string();
    }
    let Some(parts) = content.get("parts").and_then(|p| p.as_array()) else {
        return content
            .get("text")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
    };
    let mut out = String::new();
    for part in parts {
        let piece = part
            .as_str()
            .or_else(|| part.get("text").and_then(|t| t.as_str()));
        if let Some(s) = piece {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(s);
        }
    }
    out
}
