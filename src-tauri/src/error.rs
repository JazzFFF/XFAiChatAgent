//! Unified application errors returned across Tauri IPC.
//! Frontend maps `code` via `src/api/errors.ts` + i18n.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Stable machine-readable error codes (do not localize here).
pub mod codes {
    pub const VALIDATION: &str = "VALIDATION";
    pub const NOT_FOUND: &str = "NOT_FOUND";
    pub const IO: &str = "IO";
    pub const DB: &str = "DB";
    pub const NETWORK: &str = "NETWORK";
    pub const AUTH: &str = "AUTH";
    pub const VAULT: &str = "VAULT";
    pub const PARSE: &str = "PARSE";
    pub const CANCELLED: &str = "CANCELLED";
    pub const NO_PROVIDER: &str = "NO_PROVIDER";
    pub const INTERNAL: &str = "INTERNAL";
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable,
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(codes::VALIDATION, message, false)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(codes::NOT_FOUND, message, false)
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self::new(codes::IO, message, true)
    }

    pub fn db(message: impl Into<String>) -> Self {
        Self::new(codes::DB, message, true)
    }

    pub fn network(message: impl Into<String>) -> Self {
        Self::new(codes::NETWORK, message, true)
    }

    pub fn auth(message: impl Into<String>) -> Self {
        Self::new(codes::AUTH, message, false)
    }

    pub fn vault(message: impl Into<String>) -> Self {
        Self::new(codes::VAULT, message, false)
    }

    pub fn parse(message: impl Into<String>) -> Self {
        Self::new(codes::PARSE, message, false)
    }

    pub fn cancelled(message: impl Into<String>) -> Self {
        Self::new(codes::CANCELLED, message, false)
    }

    pub fn no_provider(message: impl Into<String>) -> Self {
        Self::new(codes::NO_PROVIDER, message, false)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(codes::INTERNAL, message, true)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::io(value.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::parse(value.to_string())
    }
}

/// Command result alias used by all Tauri handlers.
pub type AppResult<T> = Result<T, AppError>;
