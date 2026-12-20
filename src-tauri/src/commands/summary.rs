//! Conversation summarize via current model (P1.0 / F-P1-05).

use crate::commands::chat::resolve_chat_target;
use crate::commands::model::load_provider_http_ctx;
use crate::commands::util::now_secs;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::providers::openai_compat::{self, ChatMessage, StreamParams};
use crate::vault::Vault;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

const DEFAULT_SYSTEM_ZH: &str = "你是简洁的会话纪要助手。用中文输出（若用户消息明显以英文为主，则全文用英文）。不要开场白。用短条目，固定小标题：\n- 主题\n- 关键结论\n- 未决问题\n- 待办\n忠实于对话内容，不编造未出现的事实。";

const DEFAULT_SYSTEM_EN: &str = "You are a concise meeting/notes assistant. Write in English (if most user messages are clearly Chinese, write the whole summary in Chinese). No preamble. Use short bullets with these headings:\n- Topic\n- Key decisions\n- Open questions\n- Action items\nStay faithful to the chat; do not invent facts.";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummarizeInput {
    pub conversation_id: String,
    pub model_ref: Option<String>,
    /// Optional user focus; empty/omitted → default strategy. Persisted on the conversation.
    pub instruction: Option<String>,
    /// UI locale hint: "zh" | "en". Defaults to zh.
    pub locale: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummarizeResult {
    pub summary: String,
    pub conversation_id: String,
    pub summary_instruction: Option<String>,
}

#[tauri::command]
pub async fn conversation_summarize(
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    input: SummarizeInput,
) -> AppResult<SummarizeResult> {
    let conversation_id = input.conversation_id.clone();
    let (provider_id, model_id, _sys, _params_json) =
        resolve_chat_target(&state, &conversation_id, input.model_ref.as_deref())?;

    let instruction = input
        .instruction
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let use_en = input
        .locale
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("en"))
        .unwrap_or(false);
    let default_system = if use_en {
        DEFAULT_SYSTEM_EN
    } else {
        DEFAULT_SYSTEM_ZH
    };

    let history: Vec<(String, String)> = state.with_conn(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT role, content FROM messages
                 WHERE conversation_id = ?1 AND status != 'error'
                 ORDER BY created_at ASC, rowid ASC",
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        let rows = stmt
            .query_map(params![conversation_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(|e| AppError::db(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::db(e.to_string()))?);
        }
        Ok(out)
    })?;

    if history.is_empty() {
        return Err(AppError::validation("conversation has no messages to summarize"));
    }

    let mut transcript = String::new();
    for (role, content) in &history {
        let clip: String = content.chars().take(2000).collect();
        transcript.push_str(&format!("{role}: {clip}\n\n"));
    }
    let transcript: String = transcript.chars().take(24000).collect();

    let (system, user) = if let Some(ref focus) = instruction {
        if use_en {
            (
                format!(
                    "{default_system}\n\nThe user provided extra focus instructions. Prioritize them while staying faithful to the conversation; do not invent facts not present in the chat."
                ),
                format!(
                    "User focus instructions:\n{focus}\n\nSummarize this conversation:\n\n{transcript}"
                ),
            )
        } else {
            (
                format!(
                    "{default_system}\n\n用户另外给出了总结侧重，请优先遵循；仍须忠实于对话，不要编造未出现的内容。"
                ),
                format!("用户的总结侧重：\n{focus}\n\n请总结以下对话：\n\n{transcript}"),
            )
        }
    } else if use_en {
        (
            default_system.to_string(),
            format!("Summarize this conversation:\n\n{transcript}"),
        )
    } else {
        (
            default_system.to_string(),
            format!("请总结以下对话：\n\n{transcript}"),
        )
    };

    let messages = vec![
        ChatMessage::text("system", system),
        ChatMessage::text("user", user),
    ];

    let ctx = load_provider_http_ctx(&state, &vault, &provider_id)?;
    let summary = openai_compat::complete_chat(
        &ctx.kind,
        &ctx.base_url,
        ctx.api_key.as_ref(),
        ctx.timeout_secs,
        &model_id,
        &messages,
        &StreamParams {
            temperature: Some(0.3),
            top_p: None,
            top_k: None,
            frequency_penalty: None,
            presence_penalty: None,
            max_tokens: Some(1200),
        },
    )
    .await?;

    let now = now_secs();
    state.with_conn(|conn| {
        let n = conn
            .execute(
                "UPDATE conversations SET summary = ?1, summary_instruction = ?2, updated_at = ?3 WHERE id = ?4",
                params![summary, instruction, now, conversation_id],
            )
            .map_err(|e| AppError::db(e.to_string()))?;
        if n == 0 {
            return Err(AppError::not_found("conversation not found"));
        }
        Ok(())
    })?;

    Ok(SummarizeResult {
        summary,
        conversation_id,
        summary_instruction: instruction,
    })
}

#[tauri::command]
pub fn conversation_get_summary(
    state: State<'_, DbState>,
    conversation_id: String,
) -> AppResult<Option<String>> {
    state.with_conn(|conn| {
        let row: Option<Option<String>> = conn
            .query_row(
                "SELECT summary FROM conversations WHERE id = ?1",
                params![conversation_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        match row {
            None => Err(AppError::not_found("conversation not found")),
            Some(s) => Ok(s),
        }
    })
}
