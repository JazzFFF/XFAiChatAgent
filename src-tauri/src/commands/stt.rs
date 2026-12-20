//! Speech-to-text via OpenAI-compatible Whisper endpoint (P1.x / F-P1-04).

use crate::commands::settings;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SttTranscribeInput {
    /// Raw audio bytes as base64 (no data: prefix).
    pub audio_base64: String,
    pub mime: Option<String>,
    pub filename: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SttTranscribeResult {
    pub text: String,
    pub provider: String,
}

#[tauri::command]
pub async fn stt_transcribe(
    state: State<'_, DbState>,
    input: SttTranscribeInput,
) -> AppResult<SttTranscribeResult> {
    let (endpoint, api_key, model) = state.with_conn(|conn| {
        let endpoint = settings::get_string(conn, "stt.endpoint")?.filter(|s| !s.trim().is_empty());
        let api_key = settings::get_string(conn, "stt.api_key")?.filter(|s| !s.trim().is_empty());
        let model = settings::get_string(conn, "stt.model")?
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "whisper-1".into());
        Ok((endpoint, api_key, model))
    })?;

    let endpoint = endpoint.ok_or_else(|| {
        AppError::validation(
            "STT endpoint not configured — set stt.endpoint in Settings (OpenAI-compatible /audio/transcriptions)",
        )
    })?;
    let api_key = api_key.ok_or_else(|| {
        AppError::auth("STT API key required — set stt.api_key in Settings")
    })?;

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.audio_base64.trim())
        .map_err(|e| AppError::parse(format!("invalid audio base64: {e}")))?;
    if bytes.is_empty() {
        return Err(AppError::validation("audio is empty"));
    }
    if bytes.len() > 25 * 1024 * 1024 {
        return Err(AppError::validation("audio too large (max 25MB)"));
    }

    let mime = input
        .mime
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "audio/webm".into());
    let filename = input
        .filename
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            if mime.contains("wav") {
                "audio.wav".into()
            } else if mime.contains("mp4") || mime.contains("m4a") {
                "audio.m4a".into()
            } else if mime.contains("mpeg") || mime.contains("mp3") {
                "audio.mp3".into()
            } else {
                "audio.webm".into()
            }
        });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| AppError::network(e.to_string()))?;

    let part = reqwest::multipart::Part::bytes(bytes)
        .file_name(filename)
        .mime_str(&mime)
        .map_err(|e| AppError::validation(format!("mime: {e}")))?;

    let form = reqwest::multipart::Form::new()
        .text("model", model.clone())
        .part("file", part);

    let resp = client
        .post(&endpoint)
        .bearer_auth(&api_key)
        .multipart(form)
        .send()
        .await
        .map_err(|e| AppError::network(format!("stt request: {e}")))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| AppError::network(format!("stt body: {e}")))?;
    if !status.is_success() {
        let snippet: String = body.chars().take(240).collect();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(AppError::auth(format!("stt auth failed ({status})")));
        }
        return Err(AppError::network(format!("stt HTTP {status}: {snippet}")));
    }

    let text = parse_transcription_body(&body)?;
    if text.trim().is_empty() {
        return Err(AppError::parse("stt returned empty text"));
    }

    Ok(SttTranscribeResult {
        text: text.trim().to_string(),
        provider: "whisper_compat".into(),
    })
}

fn parse_transcription_body(body: &str) -> AppResult<String> {
    if let Ok(v) = serde_json::from_str::<Value>(body) {
        if let Some(t) = v.get("text").and_then(|x| x.as_str()) {
            return Ok(t.to_string());
        }
        return Err(AppError::parse("stt json missing text"));
    }
    // plain text response
    Ok(body.to_string())
}
