//! Multi-source chat history import (ChatGPT / Claude / generic / Chatbox / community).

use crate::commands::export::{
    insert_imported, ExportDoc, ExportMessage, ImportResult, EXPORT_FORMAT_ID,
};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use zip::ZipArchive;

pub const HISTORY_FORMAT_ID: &str = "xfai-history-v1";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryImportInput {
    pub path: Option<String>,
    /// Optional force: "auto" | "chatgpt" | "claude" | "xfai" | "generic" | "chatbox"
    pub format_hint: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryImportResult {
    pub imported: u32,
    pub skipped: u32,
    pub detected_format: String,
    pub first_conversation_id: Option<String>,
    pub titles: Vec<String>,
}

#[tauri::command]
pub fn import_history(
    app: AppHandle,
    state: State<'_, DbState>,
    input: HistoryImportInput,
) -> AppResult<HistoryImportResult> {
    let path = pick_or_path(&app, input.path)?;
    let hint = input
        .format_hint
        .as_deref()
        .unwrap_or("auto")
        .trim()
        .to_ascii_lowercase();
    import_history_path(&state, &path, &hint)
}

/// Shared entry used by legacy `import_chatgpt`.
pub fn import_history_path(
    state: &DbState,
    path: &Path,
    hint: &str,
) -> AppResult<HistoryImportResult> {
    let text = read_import_payload(path)?;
    let (detected, docs) = parse_history_payload(&text, hint)?;
    if docs.is_empty() {
        return Err(AppError::parse(format!(
            "no conversations found (detected={detected})"
        )));
    }

    let mut imported = 0u32;
    let mut skipped = 0u32;
    let mut first_conversation_id = None;
    let mut titles = Vec::new();

    for doc in docs {
        if doc.messages.is_empty() {
            skipped += 1;
            continue;
        }
        match insert_imported(state, doc) {
            Ok(ImportResult {
                conversation_id,
                title,
            }) => {
                imported += 1;
                if first_conversation_id.is_none() {
                    first_conversation_id = Some(conversation_id);
                }
                if titles.len() < 20 {
                    titles.push(title);
                }
            }
            Err(_) => skipped += 1,
        }
    }

    if imported == 0 {
        return Err(AppError::parse(format!(
            "imported 0 conversations (detected={detected}; empty or unsupported)"
        )));
    }

    Ok(HistoryImportResult {
        imported,
        skipped,
        detected_format: detected,
        first_conversation_id,
        titles,
    })
}

fn pick_or_path(app: &AppHandle, path: Option<String>) -> AppResult<PathBuf> {
    if let Some(p) = path.filter(|s| !s.trim().is_empty()) {
        return Ok(PathBuf::from(p));
    }
    let picked = app
        .dialog()
        .file()
        .add_filter(
            "Chat history",
            &["json", "zip", "md", "markdown"],
        )
        .add_filter("JSON / ZIP", &["json", "zip"])
        .add_filter("Markdown", &["md", "markdown"])
        .blocking_pick_file();
    match picked {
        Some(fp) => fp
            .into_path()
            .map_err(|e| AppError::io(format!("resolve path: {e}"))),
        None => Err(AppError::cancelled("import cancelled")),
    }
}

fn read_import_payload(path: &Path) -> AppResult<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "zip" {
        let file = std::fs::File::open(path).map_err(AppError::from)?;
        let mut archive =
            ZipArchive::new(file).map_err(|e| AppError::parse(format!("zip: {e}")))?;
        let mut preferred: Option<String> = None;
        let mut fallback: Option<String> = None;
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| AppError::parse(format!("zip entry: {e}")))?;
            let name = entry.name().replace('\\', "/").to_ascii_lowercase();
            if entry.is_dir() {
                continue;
            }
            if name.ends_with("conversations.json")
                || name.ends_with("history.json")
                || name.ends_with("chats.json")
            {
                let mut buf = String::new();
                entry
                    .read_to_string(&mut buf)
                    .map_err(|e| AppError::io(e.to_string()))?;
                preferred = Some(buf);
                break;
            }
            if name.ends_with(".json") && fallback.is_none() {
                let mut buf = String::new();
                entry
                    .read_to_string(&mut buf)
                    .map_err(|e| AppError::io(e.to_string()))?;
                fallback = Some(buf);
            }
        }
        preferred
            .or(fallback)
            .ok_or_else(|| AppError::parse("zip has no conversations JSON"))
    } else {
        let text = std::fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AppError::not_found("file not found")
            } else {
                AppError::from(e)
            }
        })?;
        if text.trim().is_empty() {
            return Err(AppError::parse("file is empty"));
        }
        Ok(text)
    }
}

fn parse_history_payload(text: &str, hint: &str) -> AppResult<(String, Vec<ExportDoc>)> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with('{') && !trimmed.starts_with('[') {
        // Markdown / plain transcript
        let doc = crate::commands::export::parse_markdown_for_import(text)?;
        return Ok(("markdown".into(), vec![doc]));
    }

    let v: Value = serde_json::from_str(text)
        .map_err(|e| AppError::parse(format!("invalid JSON: {e}")))?;

    let try_order: &[&str] = match hint {
        "chatgpt" => &["chatgpt"],
        "claude" => &["claude"],
        "xfai" => &["xfai", "xfai_history"],
        "chatbox" => &["chatbox"],
        "generic" => &["xfai_history", "generic", "deepseek"],
        _ => &[
            "xfai",
            "xfai_history",
            "chatbox",
            "claude",
            "chatgpt",
            "deepseek",
            "generic",
        ],
    };

    let mut last_err = None;
    for key in try_order {
        match *key {
            "xfai" => {
                if let Some(doc) = try_xfai_single(&v) {
                    return Ok(("xfai-chat-v1".into(), vec![doc]));
                }
            }
            "xfai_history" => {
                if let Ok(docs) = try_xfai_history(&v) {
                    if !docs.is_empty() {
                        return Ok(("xfai-history-v1".into(), docs));
                    }
                }
            }
            "chatbox" => {
                if let Ok(docs) = try_chatbox(&v) {
                    if !docs.is_empty() {
                        return Ok(("chatbox".into(), docs));
                    }
                }
            }
            "claude" => {
                if let Ok(docs) = try_claude(&v) {
                    if !docs.is_empty() {
                        return Ok(("claude".into(), docs));
                    }
                }
            }
            "chatgpt" => match try_chatgpt(&v) {
                Ok(docs) if !docs.is_empty() => return Ok(("chatgpt".into(), docs)),
                Ok(_) => {}
                Err(e) => last_err = Some(e),
            },
            "deepseek" => {
                if let Ok(docs) = try_deepseek_like(&v) {
                    if !docs.is_empty() {
                        return Ok(("deepseek-like".into(), docs));
                    }
                }
            }
            "generic" => {
                if let Ok(docs) = try_generic_multi(&v) {
                    if !docs.is_empty() {
                        return Ok(("generic".into(), docs));
                    }
                }
                if let Some(doc) = try_generic_single(&v) {
                    return Ok(("generic".into(), vec![doc]));
                }
            }
            _ => {}
        }
    }

    Err(last_err.unwrap_or_else(|| {
        AppError::parse(
            "unrecognized history format (supported: ChatGPT, Claude, xfai-chat-v1, xfai-history-v1, Chatbox, DeepSeek-like, generic JSON)",
        )
    }))
}

fn try_xfai_single(v: &Value) -> Option<ExportDoc> {
    let fmt = v.get("format").and_then(|f| f.as_str())?;
    if fmt != EXPORT_FORMAT_ID {
        return None;
    }
    serde_json::from_value::<ExportDoc>(v.clone()).ok()
}

fn try_xfai_history(v: &Value) -> AppResult<Vec<ExportDoc>> {
    let fmt = v
        .get("format")
        .and_then(|f| f.as_str())
        .unwrap_or("");
    if fmt != HISTORY_FORMAT_ID && fmt != "xfai-history-v1" {
        // also accept missing format if conversations look generic with explicit marker
        if v.get("source").and_then(|s| s.as_str()) != Some("xfai-history") {
            return Ok(vec![]);
        }
    }
    let Some(arr) = v
        .get("conversations")
        .or_else(|| v.get("chats"))
        .and_then(|a| a.as_array())
    else {
        return Ok(vec![]);
    };
    let mut out = Vec::new();
    for item in arr {
        if let Some(doc) = messages_object_to_doc(item, "Imported chat") {
            out.push(doc);
        }
    }
    Ok(out)
}

fn try_chatbox(v: &Value) -> AppResult<Vec<ExportDoc>> {
    let is_chatbox = v
        .get("__source")
        .and_then(|s| s.as_str())
        .map(|s| s.eq_ignore_ascii_case("chatbox"))
        .unwrap_or(false)
        || v.get("__version").is_some() && v.get("session").is_some();
    if !is_chatbox {
        // full backup: sessions array
        if let Some(arr) = v.get("chat-sessions").or_else(|| v.get("sessions")).and_then(|a| a.as_array())
        {
            if v.get("__source").and_then(|s| s.as_str()) == Some("chatbox")
                || v.get("version").is_some() && arr.iter().any(|x| x.get("messages").is_some())
            {
                let mut out = Vec::new();
                for s in arr {
                    if let Some(doc) = chatbox_session_to_doc(s) {
                        out.push(doc);
                    }
                }
                return Ok(out);
            }
        }
        return Ok(vec![]);
    }
    if let Some(session) = v.get("session") {
        return Ok(chatbox_session_to_doc(session).into_iter().collect());
    }
    Ok(vec![])
}

fn chatbox_session_to_doc(session: &Value) -> Option<ExportDoc> {
    let title = session
        .get("name")
        .or_else(|| session.get("title"))
        .and_then(|t| t.as_str())
        .unwrap_or("Chatbox import")
        .to_string();
    let messages = session.get("messages").and_then(|m| m.as_array())?;
    let mut out_msgs = Vec::new();
    let mut system_prompt = None;
    for m in messages {
        let role_raw = m
            .get("role")
            .or_else(|| m.get("sender"))
            .and_then(|r| r.as_str())
            .unwrap_or("");
        let role = normalize_role(role_raw);
        let content = extract_flexible_text(m);
        if content.trim().is_empty() {
            continue;
        }
        if role == "system" {
            if system_prompt.is_none() {
                system_prompt = Some(content);
            }
            continue;
        }
        if role != "user" && role != "assistant" {
            continue;
        }
        out_msgs.push(ExportMessage {
            role: role.into(),
            content,
            status: Some("complete".into()),
            created_at: None,
        });
    }
    if out_msgs.is_empty() {
        return None;
    }
    Some(ExportDoc {
        format: EXPORT_FORMAT_ID.into(),
        title,
        system_prompt,
        model_ref: None,
        params_json: None,
        messages: out_msgs,
    })
}

fn try_claude(v: &Value) -> AppResult<Vec<ExportDoc>> {
    let items: Vec<&Value> = if let Some(arr) = v.as_array() {
        arr.iter().collect()
    } else if v.get("chat_messages").is_some() {
        vec![v]
    } else {
        return Ok(vec![]);
    };

    // Heuristic: first item looks like Claude
    let sample = items.first().copied();
    let looks = sample
        .map(|s| {
            s.get("chat_messages").is_some()
                && (s.get("uuid").is_some() || s.get("name").is_some())
        })
        .unwrap_or(false);
    if !looks {
        return Ok(vec![]);
    }

    let mut out = Vec::new();
    for item in items {
        if let Some(doc) = claude_conversation_to_doc(item) {
            out.push(doc);
        }
    }
    Ok(out)
}

fn claude_conversation_to_doc(v: &Value) -> Option<ExportDoc> {
    let msgs = v.get("chat_messages")?.as_array()?;
    let title = v
        .get("name")
        .and_then(|t| t.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Claude import")
        .to_string();
    let mut out_msgs = Vec::new();
    for m in msgs {
        let sender = m.get("sender").and_then(|s| s.as_str()).unwrap_or("");
        let role = match sender {
            "human" | "user" => "user",
            "assistant" => "assistant",
            "system" => "system",
            _ => continue,
        };
        let mut content = m
            .get("text")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string())
            .unwrap_or_default();
        if content.trim().is_empty() {
            content = extract_flexible_text(m);
        }
        if content.trim().is_empty() {
            continue;
        }
        if role == "system" {
            continue;
        }
        let created_at = m
            .get("created_at")
            .and_then(|t| t.as_str())
            .map(|s| s.to_string());
        out_msgs.push(ExportMessage {
            role: role.into(),
            content,
            status: Some("complete".into()),
            created_at,
        });
    }
    if out_msgs.is_empty() {
        return None;
    }
    Some(ExportDoc {
        format: EXPORT_FORMAT_ID.into(),
        title,
        system_prompt: None,
        model_ref: v
            .get("model")
            .and_then(|m| m.as_str())
            .map(|s| format!("imported/{s}")),
        params_json: None,
        messages: out_msgs,
    })
}

fn try_chatgpt(v: &Value) -> AppResult<Vec<ExportDoc>> {
    crate::commands::chatgpt::parse_chatgpt_value(v)
}

/// DeepSeek web exporter / similar: sessions with messages role USER/ASSISTANT.
fn try_deepseek_like(v: &Value) -> AppResult<Vec<ExportDoc>> {
    let arr = v
        .get("chat_sessions")
        .or_else(|| v.get("sessions"))
        .or_else(|| v.get("data"))
        .and_then(|a| a.as_array())
        .or_else(|| v.as_array());

    let Some(arr) = arr else {
        return Ok(vec![]);
    };

    // Need at least one item with DeepSeek-ish shape (not Claude chat_messages, not ChatGPT mapping)
    let sample = arr.first();
    let looks = sample
        .map(|s| {
            let has_msgs = s.get("messages").is_some()
                || s.get("history_messages").is_some()
                || s.get("mapping").is_none() && s.get("chat_messages").is_none();
            let titleish = s.get("title").is_some() || s.get("name").is_some() || s.get("id").is_some();
            has_msgs && titleish
        })
        .unwrap_or(false);
    if !looks {
        return Ok(vec![]);
    }
    // Avoid stealing Claude/ChatGPT
    if sample.map(|s| s.get("chat_messages").is_some() || s.get("mapping").is_some()) == Some(true)
    {
        return Ok(vec![]);
    }

    let mut out = Vec::new();
    for item in arr {
        let msgs = item
            .get("messages")
            .or_else(|| item.get("history_messages"))
            .and_then(|m| m.as_array());
        let Some(msgs) = msgs else { continue };
        let title = item
            .get("title")
            .or_else(|| item.get("name"))
            .and_then(|t| t.as_str())
            .unwrap_or("DeepSeek import")
            .to_string();
        let mut out_msgs = Vec::new();
        for m in msgs {
            let role = normalize_role(
                m.get("role")
                    .or_else(|| m.get("sender"))
                    .and_then(|r| r.as_str())
                    .unwrap_or(""),
            );
            let mut content = extract_flexible_text(m);
            // include thinking as appendix if present
            if let Some(thinking) = m
                .get("thinking")
                .or_else(|| m.get("reasoning_content"))
                .and_then(|t| t.as_str())
                .filter(|s| !s.trim().is_empty())
            {
                if !content.is_empty() {
                    content.push_str("\n\n");
                }
                content.push_str("（思考过程）\n");
                content.push_str(thinking);
            }
            if content.trim().is_empty() || (role != "user" && role != "assistant") {
                continue;
            }
            out_msgs.push(ExportMessage {
                role: role.into(),
                content,
                status: Some("complete".into()),
                created_at: None,
            });
        }
        if out_msgs.is_empty() {
            continue;
        }
        out.push(ExportDoc {
            format: EXPORT_FORMAT_ID.into(),
            title,
            system_prompt: None,
            model_ref: None,
            params_json: None,
            messages: out_msgs,
        });
    }
    Ok(out)
}

fn try_generic_multi(v: &Value) -> AppResult<Vec<ExportDoc>> {
    let arr = v
        .get("conversations")
        .or_else(|| v.get("chats"))
        .or_else(|| v.get("threads"))
        .and_then(|a| a.as_array());
    let Some(arr) = arr else {
        return Ok(vec![]);
    };
    // Skip if ChatGPT-shaped
    if arr
        .first()
        .map(|s| s.get("mapping").is_some() || s.get("chat_messages").is_some())
        .unwrap_or(false)
    {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for item in arr {
        if let Some(doc) = messages_object_to_doc(item, "Imported chat") {
            out.push(doc);
        }
    }
    Ok(out)
}

fn try_generic_single(v: &Value) -> Option<ExportDoc> {
    if v.get("mapping").is_some() || v.get("chat_messages").is_some() {
        return None;
    }
    if v.get("format").and_then(|f| f.as_str()) == Some(EXPORT_FORMAT_ID) {
        return None;
    }
    messages_object_to_doc(v, "Imported chat")
}

fn messages_object_to_doc(v: &Value, default_title: &str) -> Option<ExportDoc> {
    let messages = v
        .get("messages")
        .or_else(|| v.get("history"))
        .and_then(|m| m.as_array())?;
    let title = v
        .get("title")
        .or_else(|| v.get("name"))
        .and_then(|t| t.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default_title)
        .to_string();
    let mut out_msgs = Vec::new();
    let mut system_prompt = None;
    for m in messages {
        let role = normalize_role(
            m.get("role")
                .or_else(|| m.get("sender"))
                .or_else(|| m.get("author").and_then(|a| a.get("role")))
                .and_then(|r| r.as_str())
                .unwrap_or(""),
        );
        let content = extract_flexible_text(m);
        if content.trim().is_empty() {
            continue;
        }
        if role == "system" {
            if system_prompt.is_none() {
                system_prompt = Some(content);
            }
            continue;
        }
        if role != "user" && role != "assistant" {
            continue;
        }
        out_msgs.push(ExportMessage {
            role: role.into(),
            content,
            status: Some("complete".into()),
            created_at: None,
        });
    }
    if out_msgs.is_empty() {
        return None;
    }
    Some(ExportDoc {
        format: EXPORT_FORMAT_ID.into(),
        title,
        system_prompt,
        model_ref: None,
        params_json: None,
        messages: out_msgs,
    })
}

fn normalize_role(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "user" | "human" | "prompter" | "me" => "user",
        "assistant" | "ai" | "bot" | "model" | "chatgpt" | "claude" => "assistant",
        "system" => "system",
        _ => "",
    }
}

fn extract_flexible_text(m: &Value) -> String {
    if let Some(s) = m.get("content").and_then(|c| c.as_str()) {
        return s.to_string();
    }
    if let Some(s) = m.get("text").and_then(|t| t.as_str()) {
        return s.to_string();
    }
    if let Some(s) = m.get("message").and_then(|t| t.as_str()) {
        return s.to_string();
    }
    // content as array of parts
    if let Some(arr) = m.get("content").and_then(|c| c.as_array()) {
        let mut out = String::new();
        for part in arr {
            let piece = part
                .as_str()
                .or_else(|| part.get("text").and_then(|t| t.as_str()))
                .or_else(|| part.get("content").and_then(|t| t.as_str()));
            if let Some(s) = piece {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(s);
            }
        }
        return out;
    }
    // nested content.text
    if let Some(s) = m
        .get("content")
        .and_then(|c| c.get("text"))
        .and_then(|t| t.as_str())
    {
        return s.to_string();
    }
    String::new()
}
