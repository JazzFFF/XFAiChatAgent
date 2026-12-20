//! Built-in plugin runtime (tools executed locally before streaming).

use crate::db::DbState;
use crate::error::{AppError, AppResult};
use serde_json::Value;
use std::time::Duration;

const HTTP_GET_TIMEOUT_SECS: u64 = 10;
const HTTP_GET_MAX_CHARS: usize = 8_192;

const DEFAULT_HTTP_ALLOWLIST: &[&str] = &["api.github.com", "httpbin.org"];

/// OpenAI-style tool definition. `name` is the function name exposed to the model;
/// `kind` selects the implementation template.
pub fn tool_definition_for(name: &str, kind: &str) -> Option<Value> {
    let kind = kind.trim();
    let name = name.trim();
    if name.is_empty() || kind.is_empty() {
        return None;
    }
    let base = match kind {
        "current_time" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "Return the current local date/time as an ISO-8601-like string.",
                "parameters": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            }
        }),
        "http_get" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "HTTP GET a URL. Only hosts on the plugin allowlist are permitted.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "url": {
                            "type": "string",
                            "description": "Absolute http(s) URL to fetch"
                        }
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }
            }
        }),
        "calc" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "Evaluate a numeric expression with + - * / % ^ ( ) and unary minus. No variables.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "expression": {
                            "type": "string",
                            "description": "Math expression, e.g. (2+3)*4^2"
                        }
                    },
                    "required": ["expression"],
                    "additionalProperties": false
                }
            }
        }),
        "uuid_gen" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "Generate one or more random UUIDs (v4).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "count": {
                            "type": "integer",
                            "description": "How many UUIDs to generate (1-20, default 1)"
                        }
                    },
                    "additionalProperties": false
                }
            }
        }),
        "json_format" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "Pretty-print or minify a JSON string.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "json": {
                            "type": "string",
                            "description": "Raw JSON text"
                        },
                        "mode": {
                            "type": "string",
                            "description": "pretty (default) or minify"
                        }
                    },
                    "required": ["json"],
                    "additionalProperties": false
                }
            }
        }),
        "web_search" => serde_json::json!({
            "type": "function",
            "function": {
                "name": name,
                "description": "Search the web (DuckDuckGo Instant Answer or configured Tavily).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query"
                        }
                    },
                    "required": ["query"],
                    "additionalProperties": false
                }
            }
        }),
        _ => return None,
    };
    Some(base)
}

/// Execute a plugin tool. `kind` selects implementation; `name` is only for errors.
pub async fn execute_tool(
    db: &DbState,
    kind: &str,
    arguments_json: &str,
    config_json: Option<&str>,
) -> AppResult<String> {
    match kind.trim() {
        "current_time" => Ok(current_time()),
        "http_get" => {
            let args: Value = serde_json::from_str(arguments_json).unwrap_or(Value::Null);
            let url = args
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if url.is_empty() {
                return Err(AppError::validation("http_get requires url"));
            }
            http_get(url, config_json).await
        }
        "calc" => {
            let args: Value = serde_json::from_str(arguments_json).unwrap_or(Value::Null);
            let expr = args
                .get("expression")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if expr.is_empty() {
                return Err(AppError::validation("calc requires expression"));
            }
            let v = eval_expr(expr)?;
            Ok(format!("{expr} = {v}"))
        }
        "uuid_gen" => {
            let args: Value = serde_json::from_str(arguments_json).unwrap_or(Value::Null);
            let count = args
                .get("count")
                .and_then(|v| v.as_u64())
                .unwrap_or(1)
                .clamp(1, 20) as usize;
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                out.push(crate::commands::util::new_id());
            }
            Ok(out.join("\n"))
        }
        "json_format" => {
            let args: Value = serde_json::from_str(arguments_json).unwrap_or(Value::Null);
            let raw = args
                .get("json")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if raw.is_empty() {
                return Err(AppError::validation("json_format requires json"));
            }
            let parsed: Value = serde_json::from_str(raw)
                .map_err(|e| AppError::parse(format!("invalid json: {e}")))?;
            let mode = args
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("pretty")
                .trim()
                .to_lowercase();
            if mode == "minify" || mode == "compact" {
                Ok(serde_json::to_string(&parsed)
                    .map_err(|e| AppError::parse(format!("serialize: {e}")))?)
            } else {
                Ok(serde_json::to_string_pretty(&parsed)
                    .map_err(|e| AppError::parse(format!("serialize: {e}")))?)
            }
        }
        "web_search" => {
            let args: Value = serde_json::from_str(arguments_json).unwrap_or(Value::Null);
            let query = args
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if query.is_empty() {
                return Err(AppError::validation("web_search requires query"));
            }
            let result = crate::commands::search::run_web_search(db, query).await?;
            Ok(crate::commands::search::format_hits_for_prompt(&result))
        }
        other => Err(AppError::not_found(format!("unknown plugin kind: {other}"))),
    }
}

fn current_time() -> String {
    #[cfg(windows)]
    {
        use std::mem::MaybeUninit;
        #[repr(C)]
        struct SystemTimeWin {
            w_year: u16,
            w_month: u16,
            w_day_of_week: u16,
            w_day: u16,
            w_hour: u16,
            w_minute: u16,
            w_second: u16,
            w_milliseconds: u16,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
            fn GetSystemTime(lp_system_time: *mut SystemTimeWin);
        }
        unsafe {
            let mut local = MaybeUninit::<SystemTimeWin>::uninit();
            let mut utc = MaybeUninit::<SystemTimeWin>::uninit();
            GetLocalTime(local.as_mut_ptr());
            GetSystemTime(utc.as_mut_ptr());
            let local = local.assume_init();
            let utc = utc.assume_init();
            let fmt = |st: &SystemTimeWin| {
                format!(
                    "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
                    st.w_year, st.w_month, st.w_day, st.w_hour, st.w_minute, st.w_second
                )
            };
            return format!("local={}; utc={}Z", fmt(&local), fmt(&utc));
        }
    }
    #[cfg(not(windows))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("unix_epoch_secs={secs}")
    }
}

fn parse_allowlist(config_json: Option<&str>) -> Vec<String> {
    if let Some(raw) = config_json {
        if let Ok(v) = serde_json::from_str::<Value>(raw) {
            if let Some(arr) = v.get("allowlist").and_then(|a| a.as_array()) {
                let list: Vec<String> = arr
                    .iter()
                    .filter_map(|x| x.as_str().map(|s| s.trim().to_lowercase()))
                    .filter(|s| !s.is_empty())
                    .collect();
                if !list.is_empty() {
                    return list;
                }
            }
        }
    }
    DEFAULT_HTTP_ALLOWLIST
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn host_allowed(host: &str, allowlist: &[String]) -> bool {
    let host = host.trim().to_lowercase();
    allowlist
        .iter()
        .any(|a| a == &host || host.ends_with(&format!(".{a}")))
}

async fn http_get(url: &str, config_json: Option<&str>) -> AppResult<String> {
    let parsed =
        reqwest::Url::parse(url).map_err(|e| AppError::validation(format!("bad url: {e}")))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::validation("only http/https allowed"));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::validation("url missing host"))?;
    let allowlist = parse_allowlist(config_json);
    if !host_allowed(host, &allowlist) {
        return Err(AppError::validation(format!(
            "host `{host}` not in http_get allowlist"
        )));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(HTTP_GET_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .map_err(|e| AppError::network(format!("http client: {e}")))?;

    let resp = client
        .get(parsed)
        .send()
        .await
        .map_err(|e| AppError::network(format!("http_get failed: {e}")))?;

    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| AppError::network(format!("read body: {e}")))?;
    let clipped: String = text.chars().take(HTTP_GET_MAX_CHARS).collect();
    Ok(format!("HTTP {status}\n{clipped}"))
}

/// Safe arithmetic evaluator: numbers, + - * / % ^ ( ), unary minus.
fn eval_expr(input: &str) -> AppResult<f64> {
    let chars: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.is_empty() {
        return Err(AppError::validation("empty expression"));
    }
    if chars.len() > 256 {
        return Err(AppError::validation("expression too long"));
    }
    let mut i = 0usize;
    let v = parse_expr(&chars, &mut i)?;
    if i != chars.len() {
        return Err(AppError::validation(format!(
            "unexpected character at position {i}"
        )));
    }
    if !v.is_finite() {
        return Err(AppError::validation("result is not a finite number"));
    }
    Ok(v)
}

fn parse_expr(chars: &[char], i: &mut usize) -> AppResult<f64> {
    let mut v = parse_term(chars, i)?;
    while let Some(op) = peek(chars, *i) {
        if op == '+' || op == '-' {
            *i += 1;
            let r = parse_term(chars, i)?;
            v = if op == '+' { v + r } else { v - r };
        } else {
            break;
        }
    }
    Ok(v)
}

fn parse_term(chars: &[char], i: &mut usize) -> AppResult<f64> {
    let mut v = parse_power(chars, i)?;
    while let Some(op) = peek(chars, *i) {
        if op == '*' || op == '/' || op == '%' {
            *i += 1;
            let r = parse_power(chars, i)?;
            v = match op {
                '*' => v * r,
                '/' => {
                    if r == 0.0 {
                        return Err(AppError::validation("division by zero"));
                    }
                    v / r
                }
                '%' => {
                    if r == 0.0 {
                        return Err(AppError::validation("modulo by zero"));
                    }
                    v % r
                }
                _ => unreachable!(),
            };
        } else {
            break;
        }
    }
    Ok(v)
}

fn parse_power(chars: &[char], i: &mut usize) -> AppResult<f64> {
    let base = parse_unary(chars, i)?;
    if peek(chars, *i) == Some('^') {
        *i += 1;
        let exp = parse_unary(chars, i)?;
        Ok(base.powf(exp))
    } else {
        Ok(base)
    }
}

fn parse_unary(chars: &[char], i: &mut usize) -> AppResult<f64> {
    if peek(chars, *i) == Some('+') {
        *i += 1;
        return parse_unary(chars, i);
    }
    if peek(chars, *i) == Some('-') {
        *i += 1;
        return Ok(-parse_unary(chars, i)?);
    }
    parse_primary(chars, i)
}

fn parse_primary(chars: &[char], i: &mut usize) -> AppResult<f64> {
    match peek(chars, *i) {
        Some('(') => {
            *i += 1;
            let v = parse_expr(chars, i)?;
            if peek(chars, *i) != Some(')') {
                return Err(AppError::validation("missing closing parenthesis"));
            }
            *i += 1;
            Ok(v)
        }
        Some(c) if c.is_ascii_digit() || c == '.' => parse_number(chars, i),
        Some(c) => Err(AppError::validation(format!("unexpected character '{c}'"))),
        None => Err(AppError::validation("unexpected end of expression")),
    }
}

fn parse_number(chars: &[char], i: &mut usize) -> AppResult<f64> {
    let start = *i;
    while let Some(c) = peek(chars, *i) {
        if c.is_ascii_digit() || c == '.' {
            *i += 1;
        } else {
            break;
        }
    }
    let s: String = chars[start..*i].iter().collect();
    s.parse::<f64>()
        .map_err(|_| AppError::validation(format!("invalid number `{s}`")))
}

fn peek(chars: &[char], i: usize) -> Option<char> {
    chars.get(i).copied()
}
