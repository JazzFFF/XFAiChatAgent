//! Export / import conversations as Markdown or JSON (REQ-006 / 013).

use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

pub(crate) const EXPORT_FORMAT_ID: &str = "xfai-chat-v1";
const FORMAT_ID: &str = EXPORT_FORMAT_ID;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub conversation_id: String,
    pub title: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportInput {
    pub conversation_id: String,
    pub path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportInput {
    pub path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportDoc {
    pub(crate) format: String,
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) system_prompt: Option<String>,
    #[serde(default)]
    pub(crate) model_ref: Option<String>,
    #[serde(default)]
    pub(crate) params_json: Option<String>,
    pub(crate) messages: Vec<ExportMessage>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportMessage {
    pub(crate) role: String,
    pub(crate) content: String,
    #[serde(default)]
    pub(crate) status: Option<String>,
    #[serde(default)]
    pub(crate) created_at: Option<String>,
}

struct ConvRow {
    title: String,
    system_prompt: Option<String>,
    model_ref: Option<String>,
    params_json: Option<String>,
    summary: Option<String>,
}

fn load_conv(state: &DbState, id: &str) -> AppResult<(ConvRow, Vec<ExportMessage>)> {
    state.with_conn(|conn| {
        let row: Option<(
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = conn
            .query_row(
                "SELECT title, system_prompt, model_ref, params_json, summary FROM conversations WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let (title, system_prompt, model_ref, params_json, summary) =
            row.ok_or_else(|| AppError::not_found("conversation not found"))?;

        let mut stmt = conn
            .prepare(
                "SELECT role, content, status, created_at FROM messages
                 WHERE conversation_id = ?1
                 ORDER BY created_at ASC, rowid ASC",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![id], |r| {
                Ok(ExportMessage {
                    role: r.get(0)?,
                    content: r.get(1)?,
                    status: r.get(2)?,
                    created_at: r.get(3)?,
                })
            })
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut messages = Vec::new();
        for r in rows {
            messages.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok((
            ConvRow {
                title,
                system_prompt,
                model_ref,
                params_json,
                summary,
            },
            messages,
        ))
    })
}

fn sanitize_filename(title: &str) -> String {
    let mut s: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    s = s.trim().to_string();
    if s.is_empty() {
        s = "conversation".into();
    }
    s.chars().take(80).collect()
}

fn path_from_dialog(file: tauri_plugin_dialog::FilePath) -> AppResult<PathBuf> {
    file.into_path()
        .map_err(|e| AppError::io(format!("resolve path: {e}")))
}

fn write_atomic(path: &Path, data: &str) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(AppError::from)?;
        }
    }
    let tmp = path.with_extension("writing-tmp");
    std::fs::write(&tmp, data).map_err(AppError::from)?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        AppError::from(e)
    })?;
    Ok(())
}

fn render_markdown(conv: &ConvRow, messages: &[ExportMessage]) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", conv.title));
    out.push_str(&format!("<!-- format: {FORMAT_ID} -->\n"));
    if let Some(ref m) = conv.model_ref {
        out.push_str(&format!("<!-- model-ref: {m} -->\n"));
    }
    out.push('\n');
    if let Some(ref sys) = conv.system_prompt {
        if !sys.trim().is_empty() {
            out.push_str("### system\n\n");
            out.push_str(sys.trim());
            out.push_str("\n\n");
        }
    }
    for msg in messages {
        let role = msg.role.trim();
        if role.is_empty() {
            continue;
        }
        out.push_str(&format!("### {role}\n\n"));
        out.push_str(msg.content.trim_end());
        out.push_str("\n\n");
    }
    out
}

pub(crate) fn parse_markdown_for_import(text: &str) -> AppResult<ExportDoc> {
    parse_markdown(text)
}

fn parse_markdown(text: &str) -> AppResult<ExportDoc> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return Err(AppError::parse("empty markdown file"));
    }

    let mut title = "Imported chat".to_string();
    let mut model_ref: Option<String> = None;
    let mut i = 0usize;

    // Title: first ATX h1
    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() || line.starts_with("<!--") {
            if let Some(rest) = line
                .strip_prefix("<!--")
                .and_then(|s| s.strip_suffix("-->"))
            {
                let rest = rest.trim();
                if let Some(v) = rest.strip_prefix("model-ref:") {
                    model_ref = Some(v.trim().to_string());
                }
            }
            i += 1;
            continue;
        }
        if let Some(t) = line.strip_prefix("# ") {
            title = t.trim().to_string();
            i += 1;
            break;
        }
        // No h1 — treat as content starting later
        break;
    }

    // Skip meta comments after title
    while i < lines.len() {
        let line = lines[i].trim();
        if line.is_empty() {
            i += 1;
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("<!--")
            .and_then(|s| s.strip_suffix("-->"))
        {
            let rest = rest.trim();
            if let Some(v) = rest.strip_prefix("model-ref:") {
                model_ref = Some(v.trim().to_string());
            }
            i += 1;
            continue;
        }
        break;
    }

    let mut messages: Vec<ExportMessage> = Vec::new();
    let mut system_prompt: Option<String> = None;
    let mut current_role: Option<String> = None;
    let mut buf: Vec<String> = Vec::new();

    let flush = |role: &Option<String>,
                 buf: &mut Vec<String>,
                 messages: &mut Vec<ExportMessage>,
                 system_prompt: &mut Option<String>| {
        if let Some(r) = role {
            let content = buf.join("\n").trim().to_string();
            buf.clear();
            if r == "system" {
                if !content.is_empty() {
                    *system_prompt = Some(content);
                }
            } else if matches!(r.as_str(), "user" | "assistant") {
                messages.push(ExportMessage {
                    role: r.clone(),
                    content,
                    status: Some("complete".into()),
                    created_at: None,
                });
            }
        } else {
            buf.clear();
        }
    };

    while i < lines.len() {
        let line = lines[i];
        if let Some(role) = line.trim().strip_prefix("### ") {
            let role = role.trim().to_lowercase();
            flush(&current_role, &mut buf, &mut messages, &mut system_prompt);
            current_role = Some(role);
            i += 1;
            // skip blank after heading
            if i < lines.len() && lines[i].trim().is_empty() {
                i += 1;
            }
            continue;
        }
        buf.push(line.to_string());
        i += 1;
    }
    flush(&current_role, &mut buf, &mut messages, &mut system_prompt);

    if messages.is_empty() && system_prompt.is_none() {
        return Err(AppError::parse(
            "markdown has no ### user/assistant sections",
        ));
    }

    Ok(ExportDoc {
        format: FORMAT_ID.into(),
        title,
        system_prompt,
        model_ref,
        params_json: None,
        messages,
    })
}

fn parse_json(text: &str) -> AppResult<ExportDoc> {
    let doc: ExportDoc = serde_json::from_str(text)
        .map_err(|e| AppError::parse(format!("invalid JSON: {e}")))?;
    if doc.format != FORMAT_ID && !doc.format.is_empty() {
        // Allow missing/unknown with warning via soft accept if messages present
        if doc.messages.is_empty() {
            return Err(AppError::parse(format!(
                "unsupported format: {} (expected {FORMAT_ID})",
                doc.format
            )));
        }
    }
    if doc.title.trim().is_empty() {
        return Err(AppError::parse("JSON missing title"));
    }
    for m in &doc.messages {
        if !matches!(m.role.as_str(), "user" | "assistant" | "system") {
            return Err(AppError::parse(format!("invalid role: {}", m.role)));
        }
    }
    Ok(doc)
}

pub(crate) fn insert_imported(state: &DbState, doc: ExportDoc) -> AppResult<ImportResult> {
    let conv_id = new_id();
    let now = now_secs();
    let title = doc.title.trim();
    let title = if title.is_empty() {
        "Imported chat"
    } else {
        title
    };

    state.with_conn_mut(|conn| {
        let tx = conn
            .transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute(
            "INSERT INTO conversations (id, title, folder_id, model_ref, character_id, system_prompt, params_json, pinned, created_at, updated_at)
             VALUES (?1, ?2, NULL, ?3, NULL, ?4, ?5, 0, ?6, ?6)",
            params![
                conv_id,
                title,
                doc.model_ref,
                doc.system_prompt,
                doc.params_json,
                now
            ],
        )
        .map_err(|e| AppError::db(e.to_string()))?;

        let mut t = now.parse::<u64>().unwrap_or(0);
        for m in &doc.messages {
            if m.role == "system" {
                continue; // already in conversation.system_prompt
            }
            let msg_id = new_id();
            t += 1;
            let created = m
                .created_at
                .clone()
                .unwrap_or_else(|| t.to_string());
            let status = m
                .status
                .clone()
                .unwrap_or_else(|| "complete".into());
            tx.execute(
                "INSERT INTO messages (id, conversation_id, role, content, parent_id, status, error_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5, NULL, ?6)",
                params![msg_id, conv_id, m.role, m.content, status, created],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })?;

    Ok(ImportResult {
        conversation_id: conv_id,
        title: title.to_string(),
    })
}

#[tauri::command]
pub fn export_markdown(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ExportInput,
) -> AppResult<ExportResult> {
    let (conv, messages) = load_conv(&state, &input.conversation_id)?;
    let body = render_markdown(&conv, &messages);

    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let suggested = format!("{}.md", sanitize_filename(&conv.title));
        let picked = app
            .dialog()
            .file()
            .add_filter("Markdown", &["md"])
            .set_file_name(&suggested)
            .blocking_save_file();
        match picked {
            Some(fp) => path_from_dialog(fp)?,
            None => return Err(AppError::cancelled("export cancelled")),
        }
    };

    write_atomic(&path, &body)?;
    Ok(ExportResult {
        path: path.display().to_string(),
    })
}

#[tauri::command]
pub fn export_json(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ExportInput,
) -> AppResult<ExportResult> {
    let (conv, messages) = load_conv(&state, &input.conversation_id)?;
    let doc = ExportDoc {
        format: FORMAT_ID.into(),
        title: conv.title.clone(),
        system_prompt: conv.system_prompt,
        model_ref: conv.model_ref,
        params_json: conv.params_json,
        messages,
    };
    let body = serde_json::to_string_pretty(&doc).map_err(|e| AppError::internal(e.to_string()))?;

    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let suggested = format!("{}.json", sanitize_filename(&conv.title));
        let picked = app
            .dialog()
            .file()
            .add_filter("JSON", &["json"])
            .set_file_name(&suggested)
            .blocking_save_file();
        match picked {
            Some(fp) => path_from_dialog(fp)?,
            None => return Err(AppError::cancelled("export cancelled")),
        }
    };

    write_atomic(&path, &body)?;
    Ok(ExportResult {
        path: path.display().to_string(),
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMessageInput {
    pub message_id: String,
    pub path: Option<String>,
}

/// Export a single message as Markdown (REQ-013).
#[tauri::command]
pub fn export_message_markdown(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ExportMessageInput,
) -> AppResult<ExportResult> {
    let (role, content, conv_title): (String, String, String) = state.with_conn(|conn| {
        conn.query_row(
            "SELECT m.role, m.content, c.title
             FROM messages m
             JOIN conversations c ON c.id = m.conversation_id
             WHERE m.id = ?1",
            params![input.message_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|e| AppError::db(e.to_string()))?
        .ok_or_else(|| AppError::not_found("message not found"))
    })?;

    let body = format!(
        "# {}\n\n<!-- format: {FORMAT_ID} · single-message -->\n\n### {}\n\n{}\n",
        conv_title,
        role.trim(),
        content.trim_end()
    );

    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let suggested = format!(
            "{}-{}.md",
            sanitize_filename(&conv_title),
            sanitize_filename(&role)
        );
        let picked = app
            .dialog()
            .file()
            .add_filter("Markdown", &["md"])
            .set_file_name(&suggested)
            .blocking_save_file();
        match picked {
            Some(fp) => path_from_dialog(fp)?,
            None => return Err(AppError::cancelled("export cancelled")),
        }
    };

    write_atomic(&path, &body)?;
    Ok(ExportResult {
        path: path.display().to_string(),
    })
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_print_html(conv: &ConvRow, messages: &[ExportMessage]) -> String {
    let mut body = String::new();
    body.push_str(&format!("<h1>{}</h1>\n", html_escape(&conv.title)));
    if let Some(ref m) = conv.model_ref {
        body.push_str(&format!(
            "<p class=\"meta\">model: {}</p>\n",
            html_escape(m)
        ));
    }
    if let Some(ref sum) = conv.summary {
        if !sum.trim().is_empty() {
            body.push_str("<section class=\"summary\"><h2>Summary</h2>\n");
            body.push_str(&format!("<pre>{}</pre></section>\n", html_escape(sum)));
        }
    }
    if let Some(ref sys) = conv.system_prompt {
        if !sys.trim().is_empty() {
            body.push_str("<section><h2>system</h2>\n");
            body.push_str(&format!("<pre>{}</pre></section>\n", html_escape(sys)));
        }
    }
    for msg in messages {
        let role = msg.role.trim();
        if role.is_empty() {
            continue;
        }
        body.push_str(&format!(
            "<section class=\"msg\"><h2>{}</h2>\n<pre>{}</pre></section>\n",
            html_escape(role),
            html_escape(msg.content.trim_end())
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8" />
<title>{title}</title>
<style>
  @page {{ margin: 18mm; }}
  body {{ font-family: "Segoe UI", "Noto Sans SC", "Microsoft YaHei", sans-serif;
         font-size: 12pt; line-height: 1.45; color: #1a2332; max-width: 800px; margin: 24px auto; padding: 0 16px; }}
  h1 {{ font-size: 20pt; margin-bottom: 8px; }}
  h2 {{ font-size: 12pt; color: #0f766e; margin: 18px 0 6px; text-transform: uppercase; letter-spacing: .04em; }}
  .meta {{ color: #5a6577; font-size: 10pt; }}
  pre {{ white-space: pre-wrap; word-break: break-word; font-family: inherit; margin: 0; }}
  .summary {{ background: #f0fdfa; border: 1px solid #99f6e4; border-radius: 8px; padding: 12px 14px; }}
  .msg {{ page-break-inside: avoid; border-bottom: 1px solid #e8ecf0; padding-bottom: 10px; }}
  @media print {{ body {{ margin: 0; max-width: none; }} .no-print {{ display: none; }} }}
</style>
</head>
<body>
<p class="no-print meta">提示：用浏览器打开本文件 → Ctrl+P →「另存为 PDF」。</p>
{body}
</body>
</html>
"#,
        title = html_escape(&conv.title),
        body = body
    )
}

/// Printable HTML for PDF (CJK-safe). Open in browser and print to PDF.
#[tauri::command]
pub fn export_pdf(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ExportInput,
) -> AppResult<ExportResult> {
    let (conv, messages) = load_conv(&state, &input.conversation_id)?;
    let body = render_print_html(&conv, &messages);

    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let suggested = format!("{}-print.html", sanitize_filename(&conv.title));
        let picked = app
            .dialog()
            .file()
            .add_filter("Printable HTML (PDF via print)", &["html"])
            .set_file_name(&suggested)
            .blocking_save_file();
        match picked {
            Some(fp) => path_from_dialog(fp)?,
            None => return Err(AppError::cancelled("export cancelled")),
        }
    };

    write_atomic(&path, &body)?;
    Ok(ExportResult {
        path: path.display().to_string(),
    })
}

#[tauri::command]
pub fn import_conversation(
    app: AppHandle,
    state: State<'_, DbState>,
    input: ImportInput,
) -> AppResult<ImportResult> {
    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let picked = app
            .dialog()
            .file()
            .add_filter("Conversation", &["json", "md"])
            .add_filter("JSON", &["json"])
            .add_filter("Markdown", &["md"])
            .blocking_pick_file();
        match picked {
            Some(fp) => path_from_dialog(fp)?,
            None => return Err(AppError::cancelled("import cancelled")),
        }
    };

    let text = std::fs::read_to_string(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::not_found("file not found")
        } else {
            AppError::from(e)
        }
    })?;

    if text.trim().is_empty() {
        return Err(AppError::parse("file is empty"));
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let doc = if ext == "json" || text.trim_start().starts_with('{') {
        parse_json(&text)?
    } else if ext == "md" || ext == "markdown" || text.contains("### ") {
        parse_markdown(&text)?
    } else {
        // try JSON then MD
        parse_json(&text).or_else(|_| parse_markdown(&text))?
    };

    insert_imported(&state, doc)
}
