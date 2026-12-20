//! Web search (P1.x / F-P1-03). DuckDuckGo Instant Answer by default; optional custom endpoint.

use crate::commands::settings;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchInput {
    pub query: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchHit {
    pub title: String,
    pub snippet: String,
    pub url: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchResult {
    pub query: String,
    pub hits: Vec<WebSearchHit>,
    pub provider: String,
}

#[tauri::command]
pub async fn web_search(
    state: State<'_, DbState>,
    input: WebSearchInput,
) -> AppResult<WebSearchResult> {
    run_web_search(&state, &input.query).await
}

pub async fn run_web_search(state: &DbState, query: &str) -> AppResult<WebSearchResult> {
    let query = query.trim();
    if query.is_empty() {
        return Err(AppError::validation("query required"));
    }

    let (endpoint, api_key, provider) = state.with_conn(|conn| {
        let endpoint = settings::get_string(conn, "web_search.endpoint")?;
        let api_key = settings::get_string(conn, "web_search.api_key")?;
        let provider = settings::get_string(conn, "web_search.provider")?
            .unwrap_or_else(|| "duckduckgo".into());
        Ok((endpoint, api_key, provider))
    })?;

    if provider == "tavily" || endpoint.as_deref().is_some_and(|e| e.contains("tavily")) {
        return tavily_search(query, api_key.as_deref(), endpoint.as_deref()).await;
    }

    duckduckgo_search(query).await
}

async fn duckduckgo_search(query: &str) -> AppResult<WebSearchResult> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| AppError::network(e.to_string()))?;
    let url = format!(
        "https://api.duckduckgo.com/?q={}&format=json&no_html=1&skip_disambig=1",
        urlencoding_basic(query)
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::network(format!("search failed: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::network(format!(
            "search HTTP {}",
            resp.status()
        )));
    }
    let v: Value = resp
        .json()
        .await
        .map_err(|e| AppError::parse(format!("search json: {e}")))?;

    let mut hits = Vec::new();
    if let Some(abs) = v.get("AbstractText").and_then(|x| x.as_str()) {
        if !abs.is_empty() {
            hits.push(WebSearchHit {
                title: v
                    .get("Heading")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Abstract")
                    .to_string(),
                snippet: abs.to_string(),
                url: v
                    .get("AbstractURL")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    if let Some(arr) = v.get("RelatedTopics").and_then(|x| x.as_array()) {
        for item in arr.iter().take(6) {
            if let Some(text) = item.get("Text").and_then(|x| x.as_str()) {
                hits.push(WebSearchHit {
                    title: text.chars().take(80).collect(),
                    snippet: text.to_string(),
                    url: item
                        .get("FirstURL")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            } else if let Some(topics) = item.get("Topics").and_then(|x| x.as_array()) {
                for t in topics.iter().take(3) {
                    if let Some(text) = t.get("Text").and_then(|x| x.as_str()) {
                        hits.push(WebSearchHit {
                            title: text.chars().take(80).collect(),
                            snippet: text.to_string(),
                            url: t
                                .get("FirstURL")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                        });
                    }
                }
            }
        }
    }

    Ok(WebSearchResult {
        query: query.to_string(),
        hits,
        provider: "duckduckgo".into(),
    })
}

async fn tavily_search(
    query: &str,
    api_key: Option<&str>,
    endpoint: Option<&str>,
) -> AppResult<WebSearchResult> {
    let key = api_key
        .filter(|k| !k.is_empty())
        .ok_or_else(|| AppError::auth("web_search.api_key required for Tavily"))?;
    let url = endpoint
        .filter(|e| !e.is_empty())
        .unwrap_or("https://api.tavily.com/search");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| AppError::network(e.to_string()))?;
    let body = serde_json::json!({
        "api_key": key,
        "query": query,
        "max_results": 5,
    });
    let resp = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::network(format!("tavily: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::network(format!("tavily HTTP {}", resp.status())));
    }
    let v: Value = resp
        .json()
        .await
        .map_err(|e| AppError::parse(format!("tavily json: {e}")))?;
    let mut hits = Vec::new();
    if let Some(arr) = v.get("results").and_then(|x| x.as_array()) {
        for item in arr {
            hits.push(WebSearchHit {
                title: item
                    .get("title")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                snippet: item
                    .get("content")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                url: item
                    .get("url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    Ok(WebSearchResult {
        query: query.to_string(),
        hits,
        provider: "tavily".into(),
    })
}

fn urlencoding_basic(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Format search hits for injection into chat context.
pub fn format_hits_for_prompt(result: &WebSearchResult) -> String {
    if result.hits.is_empty() {
        return format!("Web search for 「{}」 returned no results.", result.query);
    }
    let mut s = format!("Web search results for 「{}」 ({}):\n", result.query, result.provider);
    for (i, h) in result.hits.iter().enumerate() {
        s.push_str(&format!(
            "{}. {}\n   {}\n   {}\n",
            i + 1,
            h.title,
            h.snippet.chars().take(400).collect::<String>(),
            h.url
        ));
    }
    s
}
