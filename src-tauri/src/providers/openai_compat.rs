//! OpenAI-compatible chat completions SSE streaming.

use crate::error::{AppError, AppResult};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

#[derive(Debug, Clone, Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: Value,
}

impl ChatMessage {
    pub fn text(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: Value::String(content.into()),
        }
    }

    pub fn text_with_images(
        role: impl Into<String>,
        text: impl Into<String>,
        images: &[(String, String)],
    ) -> Self {
        // images: (mime, data_url)
        if images.is_empty() {
            return Self::text(role, text);
        }
        let mut parts = vec![json!({
            "type": "text",
            "text": text.into(),
        })];
        for (_mime, url) in images {
            parts.push(json!({
                "type": "image_url",
                "image_url": { "url": url },
            }));
        }
        Self {
            role: role.into(),
            content: Value::Array(parts),
        }
    }

    pub fn text_str(&self) -> String {
        match &self.content {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()).map(str::to_string))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StreamParams {
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<i64>,
    pub frequency_penalty: Option<f64>,
    pub presence_penalty: Option<f64>,
    pub max_tokens: Option<i64>,
}

pub enum StreamEvent {
    Delta(String),
    Done { usage: Option<Value> },
}

/// Approximate token count (~4 chars / token).
pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4).max(1)
}

/// Keep system messages + newest turns within context_window (tokens).
pub fn trim_messages(messages: Vec<ChatMessage>, context_window: usize) -> Vec<ChatMessage> {
    if messages.is_empty() {
        return messages;
    }
    let budget = context_window.max(1024);

    let mut system: Vec<ChatMessage> = Vec::new();
    let mut rest: Vec<ChatMessage> = Vec::new();
    for m in messages {
        if m.role == "system" {
            system.push(m);
        } else {
            rest.push(m);
        }
    }

    let system_tokens: usize = system
        .iter()
        .map(|m| estimate_tokens(&m.text_str()) + 4)
        .sum();
    let mut used = system_tokens;
    let mut kept_rev: Vec<ChatMessage> = Vec::new();

    for m in rest.into_iter().rev() {
        let cost = estimate_tokens(&m.text_str()) + 4;
        if !kept_rev.is_empty() && used + cost > budget {
            break;
        }
        if kept_rev.is_empty() && used + cost > budget {
            let mut truncated = m;
            let max_chars = budget.saturating_sub(used).saturating_mul(4).max(64);
            let t = truncated.text_str();
            if t.chars().count() > max_chars {
                let clipped: String = t
                    .chars()
                    .rev()
                    .take(max_chars)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                truncated.content = Value::String(clipped);
            }
            kept_rev.push(truncated);
            break;
        }
        used += cost;
        kept_rev.push(m);
    }

    kept_rev.reverse();
    system.extend(kept_rev);
    system
}

fn chat_url(kind: &str, base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    match kind {
        "ollama" => format!("{base}/v1/chat/completions"),
        _ => format!("{base}/chat/completions"),
    }
}

fn build_body(
    model: &str,
    messages: &[ChatMessage],
    params: &StreamParams,
    stream: bool,
    tools: Option<&[Value]>,
) -> Value {
    let mut body = json!({
        "model": model,
        "messages": messages,
        "stream": stream,
    });
    let obj = body.as_object_mut().unwrap();
    if let Some(t) = params.temperature {
        obj.insert("temperature".into(), json!(t));
    }
    if let Some(p) = params.top_p {
        obj.insert("top_p".into(), json!(p));
    }
    if let Some(k) = params.top_k {
        obj.insert("top_k".into(), json!(k));
    }
    if let Some(f) = params.frequency_penalty {
        obj.insert("frequency_penalty".into(), json!(f));
    }
    if let Some(p) = params.presence_penalty {
        obj.insert("presence_penalty".into(), json!(p));
    }
    if let Some(m) = params.max_tokens {
        obj.insert("max_tokens".into(), json!(m));
    }
    if let Some(tools) = tools {
        if !tools.is_empty() {
            obj.insert("tools".into(), Value::Array(tools.to_vec()));
            obj.insert("tool_choice".into(), json!("auto"));
        }
    }
    body
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone)]
pub struct CompletionOutcome {
    pub content: Option<String>,
    pub tool_calls: Vec<ToolCall>,
}

/// Stream chat completions; invokes `on_event` for each delta / done.
pub async fn stream_chat(
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
    model: &str,
    messages: &[ChatMessage],
    params: &StreamParams,
    cancel: CancellationToken,
    mut on_event: impl FnMut(StreamEvent) -> AppResult<()>,
) -> AppResult<()> {
    if matches!(kind, "openai_compat") && api_key.is_none() {
        return Err(AppError::auth("API key required for this provider"));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs.clamp(5, 600) as u64))
        .build()
        .map_err(|e| AppError::network(format!("http client: {e}")))?;

    let url = chat_url(kind, base_url);
    let body = build_body(model, messages, params, true, None);

    let mut req = client
        .post(&url)
        .header("Accept", "text/event-stream")
        .header("Content-Type", "application/json")
        .json(&body);

    if let Some(key) = api_key {
        req = req.bearer_auth(key.as_str());
    }

    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(AppError::cancelled("chat stopped")),
        r = req.send() => r.map_err(|e| AppError::network(format!("request failed: {e}")))?,
    };

    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        let snippet: String = text.chars().take(200).collect();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(AppError::auth(format!("provider auth failed ({status})")));
        }
        return Err(AppError::network(format!("provider HTTP {status}: {snippet}")));
    }

    let mut stream = resp.bytes_stream();
    let mut buffer = String::new();
    let mut usage: Option<Value> = None;

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                return Err(AppError::cancelled("chat stopped"));
            }
            next = stream.next() => {
                match next {
                    None => break,
                    Some(Err(e)) => {
                        return Err(AppError::network(format!("stream error: {e}")));
                    }
                    Some(Ok(bytes)) => {
                        buffer.push_str(&String::from_utf8_lossy(&bytes));
                        while let Some(idx) = buffer.find('\n') {
                            let mut line = buffer[..idx].to_string();
                            buffer.drain(..=idx);
                            if line.ends_with('\r') {
                                line.pop();
                            }
                            let line = line.trim();
                            if line.is_empty() {
                                continue;
                            }
                            if let Some(data) = line.strip_prefix("data:") {
                                let data = data.trim();
                                if data == "[DONE]" {
                                    on_event(StreamEvent::Done {
                                        usage: usage.clone(),
                                    })?;
                                    return Ok(());
                                }
                                if let Ok(v) = serde_json::from_str::<Value>(data) {
                                    if let Some(u) = v.get("usage") {
                                        usage = Some(u.clone());
                                    }
                                    if let Some(delta) = extract_delta(&v) {
                                        if !delta.is_empty() {
                                            on_event(StreamEvent::Delta(delta))?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Stream ended without [DONE]
    on_event(StreamEvent::Done { usage })?;
    Ok(())
}

/// Non-streaming chat completion; returns assistant message text.
pub async fn complete_chat(
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
    model: &str,
    messages: &[ChatMessage],
    params: &StreamParams,
) -> AppResult<String> {
    let outcome =
        complete_chat_ex(kind, base_url, api_key, timeout_secs, model, messages, params, None)
            .await?;
    outcome
        .content
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::parse("completion missing choices[0].message.content"))
}

/// Non-streaming completion that may return tool_calls when `tools` is set.
pub async fn complete_chat_ex(
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
    model: &str,
    messages: &[ChatMessage],
    params: &StreamParams,
    tools: Option<&[Value]>,
) -> AppResult<CompletionOutcome> {
    if matches!(kind, "openai_compat") && api_key.is_none() {
        return Err(AppError::auth("API key required for this provider"));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs.clamp(5, 600) as u64))
        .build()
        .map_err(|e| AppError::network(format!("http client: {e}")))?;

    let url = chat_url(kind, base_url);
    let body = build_body(model, messages, params, false, tools);

    let mut req = client
        .post(&url)
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .json(&body);

    if let Some(key) = api_key {
        req = req.bearer_auth(key.as_str());
    }

    let resp = req
        .send()
        .await
        .map_err(|e| AppError::network(format!("request failed: {e}")))?;

    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| AppError::network(format!("read body: {e}")))?;
    if !status.is_success() {
        let snippet: String = text.chars().take(200).collect();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(AppError::auth(format!("provider auth failed ({status})")));
        }
        return Err(AppError::network(format!("provider HTTP {status}: {snippet}")));
    }

    let v: Value =
        serde_json::from_str(&text).map_err(|e| AppError::parse(format!("completion JSON: {e}")))?;

    let content = v
        .pointer("/choices/0/message/content")
        .and_then(|c| c.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut tool_calls = Vec::new();
    if let Some(arr) = v
        .pointer("/choices/0/message/tool_calls")
        .and_then(|c| c.as_array())
    {
        for tc in arr {
            let id = tc
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let name = tc
                .pointer("/function/name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let arguments = tc
                .pointer("/function/arguments")
                .and_then(|x| x.as_str())
                .unwrap_or("{}")
                .to_string();
            if !name.is_empty() {
                tool_calls.push(ToolCall {
                    id,
                    name,
                    arguments,
                });
            }
        }
    }

    Ok(CompletionOutcome {
        content,
        tool_calls,
    })
}

fn extract_delta(v: &Value) -> Option<String> {
    v.pointer("/choices/0/delta/content")
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            // non-stream fallback shape
            v.pointer("/choices/0/message/content")
                .and_then(|c| c.as_str())
                .map(|s| s.to_string())
        })
}
