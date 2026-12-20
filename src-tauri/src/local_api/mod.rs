//! Local / LAN HTTP API — health / conversations / chat (Bearer auth).

use crate::commands::chat::{chat_start, ChatRuntime, ChatStartInput};
use crate::commands::settings;
use crate::commands::util::new_id;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use crate::vault::Vault;
use axum::extract::{Request, State as AxumState};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tokio_util::sync::CancellationToken;

pub const DEFAULT_PORT: u16 = 1462;
pub const BIND_LOOPBACK: &str = "127.0.0.1";
pub const BIND_LAN: &str = "0.0.0.0";

pub struct LocalApiRuntime {
    inner: Mutex<Option<Running>>,
}

struct Running {
    cancel: CancellationToken,
    port: u16,
    bind: String,
}

impl LocalApiRuntime {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    pub fn is_running(&self) -> bool {
        self.inner.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    pub fn port(&self) -> Option<u16> {
        self.inner.lock().ok().and_then(|g| g.as_ref().map(|r| r.port))
    }

    pub fn bind(&self) -> Option<String> {
        self.inner
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|r| r.bind.clone()))
    }

    fn stop(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(r) = g.take() {
                r.cancel.cancel();
            }
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalApiStatus {
    pub enabled: bool,
    pub listening: bool,
    pub port: Option<u16>,
    pub bind: String,
    pub listen_addr: Option<String>,
    pub token_set: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalApiSetEnabledInput {
    pub enabled: bool,
    pub port: Option<u16>,
    /// `127.0.0.1` (default) or `0.0.0.0` (LAN / all interfaces).
    pub bind: Option<String>,
}

#[derive(Clone)]
struct ApiState {
    app: AppHandle,
}

fn normalize_bind(raw: Option<&str>) -> AppResult<String> {
    let s = raw.unwrap_or(BIND_LOOPBACK).trim().to_lowercase();
    match s.as_str() {
        "" | "127.0.0.1" | "localhost" | "loopback" => Ok(BIND_LOOPBACK.to_string()),
        "0.0.0.0" | "*" | "lan" | "all" => Ok(BIND_LAN.to_string()),
        other => Err(AppError::validation(format!(
            "unsupported bind `{other}` — use 127.0.0.1 or 0.0.0.0"
        ))),
    }
}

fn bind_ip(bind: &str) -> IpAddr {
    if bind == BIND_LAN {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    }
}

fn add_cors_headers(res: &mut Response) {
    let h = res.headers_mut();
    h.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Authorization, Content-Type"),
    );
}

async fn cors_middleware(req: Request, next: Next) -> Response {
    if req.method() == Method::OPTIONS {
        let mut res = StatusCode::NO_CONTENT.into_response();
        add_cors_headers(&mut res);
        return res;
    }
    let mut res = next.run(req).await;
    add_cors_headers(&mut res);
    res
}

async fn auth_middleware(
    AxumState(state): AxumState<ApiState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let path = req.uri().path();
    if path == "/health" || req.method() == Method::OPTIONS {
        return Ok(next.run(req).await);
    }
    let expected = state
        .app
        .state::<DbState>()
        .with_conn(|conn| settings::get_string(conn, "local_api.token"))
        .ok()
        .flatten()
        .unwrap_or_default();
    if expected.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let auth = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))
        .unwrap_or("")
        .trim();
    if token.is_empty() || token != expected {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(next.run(req).await)
}

async fn health() -> impl IntoResponse {
    Json(json!({ "ok": true, "service": "xfai-local-api" }))
}

async fn list_conversations(
    AxumState(state): AxumState<ApiState>,
) -> Result<Json<Value>, StatusCode> {
    let db = state.app.state::<DbState>();
    let items = db
        .with_conn(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT id, title, updated_at FROM conversations
                     ORDER BY pinned DESC, updated_at DESC LIMIT 100",
                )
                .map_err(|e| AppError::db(e.to_string()))?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?,
                        "title": r.get::<_, String>(1)?,
                        "updatedAt": r.get::<_, String>(2)?,
                    }))
                })
                .map_err(|e| AppError::db(e.to_string()))?;
            let mut out = Vec::new();
            for row in rows {
                out.push(row.map_err(|e| AppError::db(e.to_string()))?);
            }
            Ok(out)
        })
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatBody {
    conversation_id: String,
    content: String,
}

async fn post_chat(
    AxumState(state): AxumState<ApiState>,
    Json(body): Json<ChatBody>,
) -> Result<Json<Value>, StatusCode> {
    let app = state.app.clone();
    let db = app.state::<DbState>();
    let vault = app.state::<Vault>();
    let runtime = app.state::<ChatRuntime>();
    let result = chat_start(
        app.clone(),
        db,
        vault,
        runtime,
        ChatStartInput {
            conversation_id: body.conversation_id,
            content: body.content,
            model_ref: None,
            with_search: Some(false),
        },
    )
    .await
    .map_err(|e| {
        if e.code == crate::error::codes::VALIDATION {
            StatusCode::BAD_REQUEST
        } else if e.code == crate::error::codes::NOT_FOUND {
            StatusCode::NOT_FOUND
        } else if e.code == crate::error::codes::AUTH || e.code == crate::error::codes::NO_PROVIDER
        {
            StatusCode::UNAUTHORIZED
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    })?;
    Ok(Json(json!({
        "userMsgId": result.user_msg_id,
        "assistantMsgId": result.assistant_msg_id,
    })))
}

fn build_router(app: AppHandle) -> Router {
    let state = ApiState { app };
    Router::new()
        .route("/health", get(health))
        .route("/conversations", get(list_conversations))
        .route("/chat", post(post_chat))
        .layer(axum::middleware::from_fn(cors_middleware))
        .layer(from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state)
}

async fn serve(app: AppHandle, bind: String, port: u16, cancel: CancellationToken) -> AppResult<()> {
    let addr = SocketAddr::from((bind_ip(&bind), port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| AppError::network(format!("bind {bind}:{port}: {e}")))?;
    let router = build_router(app);
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            cancel.cancelled().await;
        })
        .await
        .map_err(|e| AppError::network(format!("local api serve: {e}")))?;
    Ok(())
}

fn ensure_token(conn: &rusqlite::Connection) -> AppResult<String> {
    if let Some(t) = settings::get_string(conn, "local_api.token")? {
        if !t.is_empty() {
            return Ok(t);
        }
    }
    let token = new_id().replace('-', "");
    settings::set_value(conn, "local_api.token", &json!(token))?;
    Ok(token)
}

fn read_bind(conn: &rusqlite::Connection) -> AppResult<String> {
    let raw = settings::get_string(conn, "local_api.bind")?;
    normalize_bind(raw.as_deref())
}

fn status_from(
    conn: &rusqlite::Connection,
    runtime: &LocalApiRuntime,
) -> AppResult<LocalApiStatus> {
    let enabled = settings::get_bool(conn, "local_api.enabled", false)?;
    let token_set = settings::get_string(conn, "local_api.token")?
        .map(|t| !t.is_empty())
        .unwrap_or(false);
    let bind = runtime
        .bind()
        .or_else(|| read_bind(conn).ok())
        .unwrap_or_else(|| BIND_LOOPBACK.to_string());
    let port = runtime.port().or_else(|| {
        match settings::get_json(conn, "local_api.port").ok().flatten() {
            Some(Value::Number(n)) => Some(n.as_u64().unwrap_or(DEFAULT_PORT as u64) as u16),
            _ => None,
        }
    });
    let listen_addr = if runtime.is_running() {
        Some(format!("{bind}:{}", port.unwrap_or(DEFAULT_PORT)))
    } else {
        None
    };
    Ok(LocalApiStatus {
        enabled,
        listening: runtime.is_running(),
        port,
        bind,
        listen_addr,
        token_set,
    })
}

#[tauri::command]
pub fn local_api_status(
    state: State<'_, DbState>,
    runtime: State<'_, LocalApiRuntime>,
) -> AppResult<LocalApiStatus> {
    state.with_conn(|conn| status_from(conn, &runtime))
}

#[tauri::command]
pub fn local_api_set_enabled(
    app: AppHandle,
    state: State<'_, DbState>,
    runtime: State<'_, LocalApiRuntime>,
    input: LocalApiSetEnabledInput,
) -> AppResult<LocalApiStatus> {
    let port = input.port.unwrap_or(DEFAULT_PORT).clamp(1024, 65535);
    let bind = normalize_bind(input.bind.as_deref())?;
    if input.enabled {
        let _token = state.with_conn(|conn| {
            settings::set_value(conn, "local_api.enabled", &json!(true))?;
            settings::set_value(conn, "local_api.port", &json!(port))?;
            settings::set_value(conn, "local_api.bind", &json!(bind))?;
            ensure_token(conn)
        })?;
        runtime.stop();
        let cancel = CancellationToken::new();
        {
            let mut g = runtime
                .inner
                .lock()
                .map_err(|_| AppError::internal("local api lock poisoned"))?;
            *g = Some(Running {
                cancel: cancel.clone(),
                port,
                bind: bind.clone(),
            });
        }
        let app2 = app.clone();
        let bind2 = bind.clone();
        tauri::async_runtime::spawn(async move {
            let _ = serve(app2.clone(), bind2, port, cancel).await;
            if let Some(rt) = app2.try_state::<LocalApiRuntime>() {
                rt.stop();
            }
        });
    } else {
        state.with_conn(|conn| {
            settings::set_value(conn, "local_api.enabled", &json!(false))?;
            Ok(())
        })?;
        runtime.stop();
    }
    local_api_status(state, runtime)
}

#[tauri::command]
pub fn local_api_regenerate_token(
    state: State<'_, DbState>,
    runtime: State<'_, LocalApiRuntime>,
) -> AppResult<LocalApiStatus> {
    state.with_conn(|conn| {
        let token = new_id().replace('-', "");
        settings::set_value(conn, "local_api.token", &json!(token))?;
        Ok(())
    })?;
    local_api_status(state, runtime)
}

/// Restart listener on app launch if previously enabled.
pub fn maybe_autostart(app: &AppHandle) {
    let db = app.state::<DbState>();
    let runtime = app.state::<LocalApiRuntime>();
    let enabled = db
        .with_conn(|conn| settings::get_bool(conn, "local_api.enabled", false))
        .unwrap_or(false);
    if !enabled {
        return;
    }
    let (port, bind) = db
        .with_conn(|conn| {
            let port = match settings::get_json(conn, "local_api.port")? {
                Some(Value::Number(n)) => n.as_u64().unwrap_or(DEFAULT_PORT as u64) as u16,
                _ => DEFAULT_PORT,
            };
            let bind = read_bind(conn)?;
            Ok((port, bind))
        })
        .unwrap_or((DEFAULT_PORT, BIND_LOOPBACK.to_string()));
    let _ = local_api_set_enabled(
        app.clone(),
        db,
        runtime,
        LocalApiSetEnabledInput {
            enabled: true,
            port: Some(port),
            bind: Some(bind),
        },
    );
}
