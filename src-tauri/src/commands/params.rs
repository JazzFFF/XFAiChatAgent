//! Chat generation params validation → conversation.params_json.

use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<i64>,
}

const ALLOWED_KEYS: &[&str] = &[
    "temperature",
    "topP",
    "topK",
    "frequencyPenalty",
    "presencePenalty",
    "maxTokens",
    "contextWindow",
];

/// Validate ranges; reject unknown keys; return canonical JSON string.
pub fn validate_params_json(raw: &Value) -> AppResult<String> {
    let obj = raw
        .as_object()
        .ok_or_else(|| AppError::validation("params must be a JSON object"))?;

    for key in obj.keys() {
        if !ALLOWED_KEYS.contains(&key.as_str()) {
            return Err(AppError::validation(format!("unknown param: {key}")));
        }
    }

    let params: ChatParams = serde_json::from_value(raw.clone())
        .map_err(|e| AppError::validation(format!("params parse: {e}")))?;

    if let Some(t) = params.temperature {
        if !(0.0..=2.0).contains(&t) {
            return Err(AppError::validation("temperature must be 0..=2"));
        }
    }
    if let Some(p) = params.top_p {
        if !(0.0..=1.0).contains(&p) {
            return Err(AppError::validation("topP must be 0..=1"));
        }
    }
    if let Some(k) = params.top_k {
        if !(0..=1000).contains(&k) {
            return Err(AppError::validation("topK must be 0..=1000"));
        }
    }
    if let Some(f) = params.frequency_penalty {
        if !(-2.0..=2.0).contains(&f) {
            return Err(AppError::validation("frequencyPenalty must be -2..=2"));
        }
    }
    if let Some(p) = params.presence_penalty {
        if !(-2.0..=2.0).contains(&p) {
            return Err(AppError::validation("presencePenalty must be -2..=2"));
        }
    }
    if let Some(m) = params.max_tokens {
        if !(1..=1_000_000).contains(&m) {
            return Err(AppError::validation("maxTokens must be 1..=1000000"));
        }
    }
    if let Some(c) = params.context_window {
        if !(1024..=2_000_000).contains(&c) {
            return Err(AppError::validation("contextWindow must be 1024..=2000000"));
        }
    }

    serde_json::to_string(&params).map_err(|e| AppError::internal(e.to_string()))
}
