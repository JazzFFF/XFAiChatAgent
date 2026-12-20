//! Remote provider HTTP helpers (OpenAI-compat + Ollama).
//! Never log API keys.

pub mod openai_compat;

use crate::error::{AppError, AppResult};
use serde::Deserialize;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

#[derive(Debug, Clone)]
pub struct RemoteModel {
    pub model_id: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAiModelsResponse {
    data: Vec<OpenAiModel>,
}

#[derive(Debug, Deserialize)]
struct OpenAiModel {
    id: String,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
}

fn client(timeout_secs: i64) -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs.clamp(5, 600) as u64))
        .build()
        .map_err(|e| AppError::network(format!("http client: {e}")))
}

fn map_status(status: reqwest::StatusCode, body: &str) -> AppError {
    let snippet: String = body.chars().take(200).collect();
    if status.as_u16() == 401 || status.as_u16() == 403 {
        AppError::auth(format!("provider auth failed ({status})"))
    } else {
        AppError::network(format!("provider HTTP {status}: {snippet}"))
    }
}

/// Connectivity check; returns latency in milliseconds.
pub async fn test_connection(
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
) -> AppResult<u64> {
    let started = Instant::now();
    match kind {
        "ollama" => {
            let _ = fetch_ollama_tags(base_url, timeout_secs).await?;
        }
        "openai_compat" => {
            let key = api_key.ok_or_else(|| AppError::auth("API key required for this provider"))?;
            let _ = fetch_openai_models(base_url, key, timeout_secs).await?;
        }
        other => {
            return Err(AppError::validation(format!("unsupported kind: {other}")));
        }
    }
    Ok(started.elapsed().as_millis() as u64)
}

pub async fn list_remote_models(
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
) -> AppResult<Vec<RemoteModel>> {
    match kind {
        "ollama" => fetch_ollama_tags(base_url, timeout_secs).await,
        "openai_compat" => {
            let key = api_key.ok_or_else(|| AppError::auth("API key required for this provider"))?;
            fetch_openai_models(base_url, key, timeout_secs).await
        }
        other => Err(AppError::validation(format!("unsupported kind: {other}"))),
    }
}

async fn fetch_openai_models(
    base_url: &str,
    api_key: &str,
    timeout_secs: i64,
) -> AppResult<Vec<RemoteModel>> {
    let client = client(timeout_secs)?;
    let url = format!("{}/models", base_url.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .bearer_auth(api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::network(format!("request failed: {e}")))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| AppError::network(format!("read body: {e}")))?;
    if !status.is_success() {
        return Err(map_status(status, &text));
    }
    let parsed: OpenAiModelsResponse =
        serde_json::from_str(&text).map_err(|e| AppError::parse(format!("models JSON: {e}")))?;
    Ok(parsed
        .data
        .into_iter()
        .map(|m| RemoteModel {
            model_id: m.id.clone(),
            display_name: Some(m.id),
        })
        .collect())
}

async fn fetch_ollama_tags(base_url: &str, timeout_secs: i64) -> AppResult<Vec<RemoteModel>> {
    let client = client(timeout_secs)?;
    let url = format!("{}/api/tags", base_url.trim_end_matches('/'));
    let resp = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| AppError::network(format!("request failed: {e}")))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| AppError::network(format!("read body: {e}")))?;
    if !status.is_success() {
        return Err(map_status(status, &text));
    }
    let parsed: OllamaTagsResponse =
        serde_json::from_str(&text).map_err(|e| AppError::parse(format!("tags JSON: {e}")))?;
    Ok(parsed
        .models
        .into_iter()
        .map(|m| RemoteModel {
            model_id: m.name.clone(),
            display_name: Some(m.name),
        })
        .collect())
}
