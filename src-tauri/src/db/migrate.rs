//! Simple ordered SQL migrations (embedded).

use crate::error::{AppError, AppResult};
use rusqlite::Connection;

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "001_init",
        sql: include_str!("../../migrations/001_init.sql"),
    },
    Migration {
        version: 2,
        name: "002_tags",
        sql: include_str!("../../migrations/002_tags.sql"),
    },
    Migration {
        version: 3,
        name: "003_summary",
        sql: include_str!("../../migrations/003_summary.sql"),
    },
    Migration {
        version: 4,
        name: "004_branch",
        sql: include_str!("../../migrations/004_branch.sql"),
    },
    Migration {
        version: 5,
        name: "005_attachments",
        sql: include_str!("../../migrations/005_attachments.sql"),
    },
    Migration {
        version: 6,
        name: "006_plugins",
        sql: include_str!("../../migrations/006_plugins.sql"),
    },
    Migration {
        version: 7,
        name: "007_conversation_plugins",
        sql: include_str!("../../migrations/007_conversation_plugins.sql"),
    },
    Migration {
        version: 8,
        name: "008_prompt_recommended_character",
        sql: include_str!("../../migrations/008_prompt_recommended_character.sql"),
    },
    Migration {
        version: 9,
        name: "009_summary_instruction",
        sql: include_str!("../../migrations/009_summary_instruction.sql"),
    },
];
pub fn run(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )
    .map_err(|e| AppError::db(e.to_string()))?;

    let current: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM _migrations",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    for m in MIGRATIONS {
        if m.version <= current {
            continue;
        }
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| AppError::db(e.to_string()))?;
        tx.execute_batch(m.sql)
            .map_err(|e| AppError::db(format!("migration {}: {e}", m.name)))?;
        let now = chrono_like_now();
        tx.execute(
            "INSERT INTO _migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![m.version, m.name, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        tx.commit()
            .map_err(|e| AppError::db(e.to_string()))?;
        if m.version == 4 {
            crate::commands::branch::backfill_linear_parents(conn)?;
        }
    }
    Ok(())
}

fn chrono_like_now() -> String {
    // RFC3339-ish UTC without extra dep; good enough for migration stamps.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}
