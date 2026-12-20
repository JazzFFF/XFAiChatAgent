//! Streaming chat: chat_start / chat_stop + context trim (REQ-002 / 011 / 016 / 018).

use crate::commands::model::{load_provider_http_ctx, ProviderHttpCtx};
use crate::commands::params::ChatParams;
use crate::commands::settings;
use crate::commands::util::{new_id, now_secs};
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::plugins;
use crate::providers::openai_compat::{self, ChatMessage, StreamEvent, StreamParams};
use crate::vault::Vault;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

/// Injected when settings `chat.rigorous_mode` is true (anti-hallucination).
const RIGOROUS_SYSTEM_PROMPT: &str = r#"【严谨回答模式 · 降低幻觉】
你必须遵守：
1. 区分「事实」「推断」「不确定」。无依据时明确说不知道或需要核实，禁止编造。
2. 禁止伪造：链接、论文、法规编号、数据、引语、未发生的对话。
3. 涉及医疗/法律/金融等：仅作一般信息参考，提醒用户咨询专业人士；不做诊断或确定性建议。
4. 若用户开启了网页搜索结果，优先依据检索摘要作答，并标明哪些来自检索、哪些是推断。
5. 回答结构优先：结论 → 依据/不确定点 → 可核对的下一步。"#;

pub struct ChatRuntime {
    inflight: Mutex<HashMap<String, CancellationToken>>,
}

impl ChatRuntime {
    pub fn new() -> Self {
        Self {
            inflight: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn register(&self, msg_id: &str, token: CancellationToken) -> AppResult<()> {
        let mut map = self
            .inflight
            .lock()
            .map_err(|_| AppError::internal("chat lock poisoned"))?;
        map.insert(msg_id.to_string(), token);
        Ok(())
    }

    fn take(&self, msg_id: &str) -> Option<CancellationToken> {
        self.inflight
            .lock()
            .ok()
            .and_then(|mut m| m.remove(msg_id))
    }

    fn cancel(&self, msg_id: &str) -> bool {
        if let Ok(map) = self.inflight.lock() {
            if let Some(t) = map.get(msg_id) {
                t.cancel();
                return true;
            }
        }
        false
    }

    /// Cancel any inflight generations for the given message ids.
    pub(crate) fn cancel_many(&self, ids: &[String]) {
        if let Ok(map) = self.inflight.lock() {
            for id in ids {
                if let Some(t) = map.get(id) {
                    t.cancel();
                }
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatStartInput {
    pub conversation_id: String,
    pub content: String,
    pub model_ref: Option<String>,
    #[serde(default)]
    pub with_search: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatStartResult {
    pub user_msg_id: String,
    pub assistant_msg_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChunkPayload {
    msg_id: String,
    delta: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DonePayload {
    msg_id: String,
    usage: Option<serde_json::Value>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorPayload {
    msg_id: String,
    code: String,
    message: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TrimPayload {
    msg_id: String,
    conversation_id: String,
    dropped: usize,
}

pub(crate) fn parse_model_ref(model_ref: &str) -> AppResult<(String, String)> {
    let (provider_id, model_id) = model_ref
        .split_once('/')
        .ok_or_else(|| AppError::validation("modelRef must be providerId/modelId"))?;
    if provider_id.is_empty() || model_id.is_empty() {
        return Err(AppError::validation("modelRef must be providerId/modelId"));
    }
    Ok((provider_id.to_string(), model_id.to_string()))
}

fn load_history(
    conn: &rusqlite::Connection,
    conversation_id: &str,
    exclude_assistant_id: &str,
) -> AppResult<Vec<ChatMessage>> {
    use crate::commands::branch::{path_to_root, resolve_leaf};

    let leaf = resolve_leaf(conn, conversation_id)?;
    let path = match leaf {
        Some(leaf_id) => path_to_root(conn, &leaf_id)?,
        None => Vec::new(),
    };

    let mut out = Vec::new();
    for msg in path {
        if msg.id == exclude_assistant_id {
            continue;
        }
        if msg.status == "error" {
            continue;
        }
        if msg.role != "user" && msg.role != "assistant" && msg.role != "system" {
            continue;
        }
        out.push(ChatMessage::text(msg.role, msg.content));
    }
    Ok(out)
}

fn update_message_content(
    state: &DbState,
    msg_id: &str,
    content: &str,
    status: &str,
    error_json: Option<&str>,
) -> AppResult<()> {
    state.with_conn(|conn| {
        conn.execute(
            "UPDATE messages SET content = ?1, status = ?2, error_json = ?3 WHERE id = ?4",
            params![content, status, error_json, msg_id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

pub(crate) fn touch_conversation(state: &DbState, conversation_id: &str) -> AppResult<()> {
    let now = now_secs();
    state.with_conn(|conn| {
        conn.execute(
            "UPDATE conversations SET updated_at = ?1 WHERE id = ?2",
            params![now, conversation_id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        Ok(())
    })
}

/// Resolve model + params for a conversation; optionally persist model_ref.
pub(crate) fn resolve_chat_target(
    state: &DbState,
    conversation_id: &str,
    model_ref_override: Option<&str>,
) -> AppResult<(String, String, Option<String>, Option<String>)> {
    state.with_conn(|conn| {
        let row: Option<(Option<String>, Option<String>, Option<String>)> = conn
            .query_row(
                "SELECT model_ref, system_prompt, params_json FROM conversations WHERE id = ?1",
                params![conversation_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?;
        let (existing_ref, system_prompt, params_json) =
            row.ok_or_else(|| AppError::not_found("conversation not found"))?;

        let model_ref = model_ref_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .or(existing_ref)
            .ok_or_else(|| {
                AppError::no_provider("set modelRef (providerId/modelId) before chatting")
            })?;

        if let Some(mr) = model_ref_override {
            let mr = mr.trim();
            if !mr.is_empty() {
                conn.execute(
                    "UPDATE conversations SET model_ref = ?1, updated_at = ?2 WHERE id = ?3",
                    params![mr, now_secs(), conversation_id],
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            }
        }

        let (provider_id, model_id) = parse_model_ref(&model_ref)?;
        Ok((provider_id, model_id, system_prompt, params_json))
    })
}

/// Insert streaming assistant row and spawn SSE (user message already in DB).
pub(crate) fn begin_assistant_reply(
    app: AppHandle,
    state: &DbState,
    vault: &Vault,
    runtime: &ChatRuntime,
    conversation_id: &str,
    user_msg_id: &str,
    model_ref_override: Option<&str>,
) -> AppResult<String> {
    begin_assistant_reply_ex(
        app,
        state,
        vault,
        runtime,
        conversation_id,
        user_msg_id,
        model_ref_override,
        Vec::new(),
        None,
    )
}

pub(crate) fn begin_assistant_reply_ex(
    app: AppHandle,
    state: &DbState,
    vault: &Vault,
    runtime: &ChatRuntime,
    conversation_id: &str,
    user_msg_id: &str,
    model_ref_override: Option<&str>,
    images: Vec<(String, String)>,
    search_context: Option<String>,
) -> AppResult<String> {
    let (provider_id, model_id, system_prompt, params_json) =
        resolve_chat_target(state, conversation_id, model_ref_override)?;

    let ctx = load_provider_http_ctx(state, vault, &provider_id)?;
    if ctx.kind == "openai_compat" && ctx.api_key.is_none() {
        return Err(AppError::auth("API key required — configure in Models"));
    }

    let assistant_msg_id = new_id();
    let now = now_secs();
    state.with_conn(|conn| {
        conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, parent_id, status, error_json, created_at)
             VALUES (?1, ?2, 'assistant', '', ?3, 'streaming', NULL, ?4)",
            params![assistant_msg_id, conversation_id, user_msg_id, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        crate::commands::branch::set_active_leaf(conn, conversation_id, &assistant_msg_id)?;
        Ok(())
    })?;
    let _ = touch_conversation(state, conversation_id);

    let enabled_plugins: Vec<(String, String, Option<String>)> = state
        .with_conn(|conn| {
            crate::commands::plugin::list_enabled_tools(conn, Some(conversation_id))
        })
        .unwrap_or_default();

    spawn_stream(
        app,
        state,
        runtime,
        conversation_id,
        &assistant_msg_id,
        user_msg_id,
        &model_id,
        system_prompt,
        params_json,
        ctx,
        images,
        search_context,
        enabled_plugins,
    )?;

    Ok(assistant_msg_id)
}

fn spawn_stream(
    app: AppHandle,
    state: &DbState,
    runtime: &ChatRuntime,
    conversation_id: &str,
    assistant_msg_id: &str,
    user_msg_id: &str,
    model_id: &str,
    system_prompt: Option<String>,
    params_json: Option<String>,
    ctx: ProviderHttpCtx,
    images: Vec<(String, String)>,
    search_context: Option<String>,
    enabled_plugins: Vec<(String, String, Option<String>)>,
) -> AppResult<()> {
    let chat_params: ChatParams = params_json
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let context_window = chat_params.context_window.unwrap_or(8192).max(1024) as usize;
    let stream_params = StreamParams {
        temperature: chat_params.temperature,
        top_p: chat_params.top_p,
        top_k: chat_params.top_k,
        frequency_penalty: chat_params.frequency_penalty,
        presence_penalty: chat_params.presence_penalty,
        max_tokens: chat_params.max_tokens,
    };

    let mut history =
        state.with_conn(|conn| load_history(conn, conversation_id, assistant_msg_id))?;

    if let Some(ref search) = search_context {
        history.insert(
            0,
            ChatMessage::text(
                "system",
                format!("Use the following web search results when helpful.\n\n{search}"),
            ),
        );
    }

    if !images.is_empty() {
        if let Some(pos) = history.iter().rposition(|m| m.role == "user") {
            let text = history[pos].text_str();
            history[pos] = ChatMessage::text_with_images("user", text, &images);
        } else {
            // fallback: load user content from DB
            let text: String = state.with_conn(|conn| {
                conn.query_row(
                    "SELECT content FROM messages WHERE id = ?1",
                    params![user_msg_id],
                    |r| r.get(0),
                )
                .map_err(|e| AppError::db(e.to_string()))
            })?;
            history.push(ChatMessage::text_with_images("user", text, &images));
        }
    }

    if let Some(sys) = system_prompt {
        if !sys.trim().is_empty() {
            history.insert(0, ChatMessage::text("system", sys));
        }
    }
    // Global rigorous mode (settings) — prepend so it applies with character prompts too.
    let rigorous = state
        .with_conn(|conn| settings::get_bool(conn, "chat.rigorous_mode", true))
        .unwrap_or(true);
    if rigorous {
        history.insert(0, ChatMessage::text("system", RIGOROUS_SYSTEM_PROMPT));
    }
    let history_len = history.len();
    let messages = openai_compat::trim_messages(history, context_window);
    if messages.len() < history_len {
        let _ = app.emit(
            "chat://trim",
            TrimPayload {
                msg_id: assistant_msg_id.to_string(),
                conversation_id: conversation_id.to_string(),
                dropped: history_len - messages.len(),
            },
        );
    }

    let cancel = CancellationToken::new();
    runtime.register(assistant_msg_id, cancel.clone())?;

    let app2 = app;
    let msg_id = assistant_msg_id.to_string();
    let kind = ctx.kind;
    let base_url = ctx.base_url;
    let timeout_secs = ctx.timeout_secs;
    let api_key: Option<Zeroizing<String>> = ctx.api_key;
    let model_id_owned = model_id.to_string();
    let tool_defs: Vec<Value> = enabled_plugins
        .iter()
        .filter_map(|(id, kind, _)| plugins::tool_definition_for(id, kind))
        .collect();
    let plugin_cfgs: HashMap<String, Option<String>> = enabled_plugins
        .iter()
        .map(|(id, _, cfg)| (id.clone(), cfg.clone()))
        .collect();
    let plugin_kinds: HashMap<String, String> = enabled_plugins
        .into_iter()
        .map(|(id, kind, _)| (id, kind))
        .collect();

    tauri::async_runtime::spawn(async move {
        let db = app2.state::<DbState>();
        let runtime = app2.state::<ChatRuntime>();

        let mut messages = messages;

        // Optional tool rounds (max 2) before streaming; failures are ignored.
        if !tool_defs.is_empty() {
            match enrich_with_plugins(
                &db,
                &kind,
                &base_url,
                api_key.as_ref(),
                timeout_secs,
                &model_id_owned,
                &messages,
                &stream_params,
                &tool_defs,
                &plugin_cfgs,
                &plugin_kinds,
            )
            .await
            {
                Ok(enriched) => messages = enriched,
                Err(_) => { /* continue without tools */ }
            }
        }

        let mut accumulated = String::new();
        let emit_app = app2.clone();
        let mid = msg_id.clone();

        let result = openai_compat::stream_chat(
            &kind,
            &base_url,
            api_key.as_ref(),
            timeout_secs,
            &model_id_owned,
            &messages,
            &stream_params,
            cancel,
            |ev| {
                match ev {
                    StreamEvent::Delta(delta) => {
                        accumulated.push_str(&delta);
                        let _ = emit_app.emit(
                            "chat://chunk",
                            ChunkPayload {
                                msg_id: mid.clone(),
                                delta,
                            },
                        );
                    }
                    StreamEvent::Done { usage } => {
                        let _ = emit_app.emit(
                            "chat://done",
                            DonePayload {
                                msg_id: mid.clone(),
                                usage,
                            },
                        );
                    }
                }
                Ok(())
            },
        )
        .await;

        let _ = runtime.take(&msg_id);

        match result {
            Ok(()) => {
                let _ = update_message_content(&db, &msg_id, &accumulated, "complete", None);
            }
            Err(e) if e.code == crate::error::codes::CANCELLED => {
                let _ = update_message_content(&db, &msg_id, &accumulated, "cancelled", None);
                let _ = app2.emit(
                    "chat://done",
                    DonePayload {
                        msg_id: msg_id.clone(),
                        usage: None,
                    },
                );
            }
            Err(e) => {
                let err_json = json!({ "code": e.code, "message": e.message }).to_string();
                let _ = update_message_content(
                    &db,
                    &msg_id,
                    &accumulated,
                    "error",
                    Some(&err_json),
                );
                let _ = app2.emit(
                    "chat://error",
                    ErrorPayload {
                        msg_id: msg_id.clone(),
                        code: e.code,
                        message: e.message,
                    },
                );
            }
        }
    });

    Ok(())
}

async fn enrich_with_plugins(
    db: &DbState,
    kind: &str,
    base_url: &str,
    api_key: Option<&Zeroizing<String>>,
    timeout_secs: i64,
    model: &str,
    messages: &[ChatMessage],
    params: &StreamParams,
    tool_defs: &[Value],
    plugin_cfgs: &HashMap<String, Option<String>>,
    plugin_kinds: &HashMap<String, String>,
) -> AppResult<Vec<ChatMessage>> {
    let mut msgs = messages.to_vec();
    for _round in 0..2 {
        let outcome = openai_compat::complete_chat_ex(
            kind,
            base_url,
            api_key,
            timeout_secs,
            model,
            &msgs,
            params,
            Some(tool_defs),
        )
        .await?;
        if outcome.tool_calls.is_empty() {
            break;
        }
        for tc in outcome.tool_calls {
            let cfg = plugin_cfgs.get(&tc.name).and_then(|c| c.as_deref());
            let tool_kind = plugin_kinds
                .get(&tc.name)
                .map(|s| s.as_str())
                .unwrap_or(tc.name.as_str());
            let result = match plugins::execute_tool(db, tool_kind, &tc.arguments, cfg).await {
                Ok(s) => s,
                Err(e) => format!("tool error: {}", e.message),
            };
            msgs.push(ChatMessage::text(
                "system",
                format!(
                    "Tool `{}` (call {}) result:\n{result}",
                    tc.name,
                    if tc.id.is_empty() { "-" } else { &tc.id }
                ),
            ));
        }
    }
    Ok(msgs)
}

#[tauri::command]
pub async fn chat_start(
    app: AppHandle,
    state: State<'_, DbState>,
    vault: State<'_, Vault>,
    runtime: State<'_, ChatRuntime>,
    input: ChatStartInput,
) -> AppResult<ChatStartResult> {
    let content = input.content.trim();
    if content.is_empty() {
        return Err(AppError::validation("content must not be empty"));
    }

    let user_msg_id = new_id();
    let now = now_secs();
    let (images, _bound) = state.with_conn(|conn| {
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM conversations WHERE id = ?1",
                params![input.conversation_id],
                |_| Ok(true),
            )
            .optional()
            .map_err(|e| AppError::db(e.to_string()))?
            .unwrap_or(false);
        if !exists {
            return Err(AppError::not_found("conversation not found"));
        }
        let parent_id = crate::commands::branch::resolve_leaf(conn, &input.conversation_id)?;
        let mut user_content = content.to_string();
        let extracts =
            crate::commands::attachment::pending_extracts(conn, &input.conversation_id)?;
        if !extracts.is_empty() {
            user_content.push_str("\n\n---\nAttached files:\n\n");
            user_content.push_str(&extracts.join("\n\n"));
        }
        let images =
            crate::commands::attachment::pending_images(conn, &input.conversation_id)?;
        if !images.is_empty() {
            user_content.push_str(&format!(
                "\n\n[{} image(s) attached for vision]",
                images.len()
            ));
        }
        conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content, parent_id, status, error_json, created_at)
             VALUES (?1, ?2, 'user', ?3, ?4, 'complete', NULL, ?5)",
            params![user_msg_id, input.conversation_id, user_content, parent_id, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        crate::commands::attachment::bind_pending_to_message(
            conn,
            &input.conversation_id,
            &user_msg_id,
        )?;
        crate::commands::branch::set_active_leaf(conn, &input.conversation_id, &user_msg_id)?;
        Ok((images, ()))
    })?;

    let search_context = if input.with_search.unwrap_or(false) {
        match crate::commands::search::run_web_search(&state, content).await {
            Ok(r) => Some(crate::commands::search::format_hits_for_prompt(&r)),
            Err(e) => Some(format!("Web search failed: {}", e.message)),
        }
    } else {
        None
    };

    let assistant_msg_id = begin_assistant_reply_ex(
        app,
        &state,
        &vault,
        &runtime,
        &input.conversation_id,
        &user_msg_id,
        input.model_ref.as_deref(),
        images,
        search_context,
    )?;

    Ok(ChatStartResult {
        user_msg_id,
        assistant_msg_id,
    })
}

#[tauri::command]
pub fn chat_stop(runtime: State<'_, ChatRuntime>, assistant_msg_id: String) -> AppResult<()> {
    if !runtime.cancel(&assistant_msg_id) {
        return Err(AppError::not_found("no inflight generation for this message"));
    }
    Ok(())
}
