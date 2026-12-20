//! Full-database ZIP backup / restore (P1.0 / F-P1-02).
//! API keys stay in OS vault — only SQLite (+ WAL companions if present) are packaged.

use crate::commands::util::now_secs;
use crate::db::DbState;
use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const BACKUP_FORMAT: &str = "xfai-backup-v1";
const DB_ENTRY: &str = "xfai_chat.db";
const MANIFEST_ENTRY: &str = "manifest.json";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPathInput {
    pub path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    exported_at: String,
    schema_version: i64,
    note: String,
}

#[tauri::command]
pub fn backup_export_zip(
    app: AppHandle,
    state: State<'_, DbState>,
    input: BackupPathInput,
) -> AppResult<BackupResult> {
    let schema_version = state.schema_version()?;
    state.checkpoint()?;

    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let suggested = format!("xfai-backup-{}.zip", now_secs());
        let picked = app
            .dialog()
            .file()
            .add_filter("Backup ZIP", &["zip"])
            .set_file_name(&suggested)
            .blocking_save_file();
        match picked {
            Some(fp) => fp
                .into_path()
                .map_err(|e| AppError::io(format!("resolve path: {e}")))?,
            None => return Err(AppError::cancelled("backup cancelled")),
        }
    };

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(AppError::from)?;
        }
    }

    let file = File::create(&path).map_err(AppError::from)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let manifest = Manifest {
        format: BACKUP_FORMAT.into(),
        exported_at: now_secs(),
        schema_version,
        note: "SQLite database only. API keys remain in OS/keyring vault and are not included."
            .into(),
    };
    let manifest_json =
        serde_json::to_vec_pretty(&manifest).map_err(|e| AppError::internal(e.to_string()))?;
    zip.start_file(MANIFEST_ENTRY, opts)
        .map_err(|e| AppError::io(e.to_string()))?;
    zip.write_all(&manifest_json)
        .map_err(|e| AppError::io(e.to_string()))?;

    zip.start_file(DB_ENTRY, opts)
        .map_err(|e| AppError::io(e.to_string()))?;
    let mut db_file = File::open(&state.path).map_err(AppError::from)?;
    std::io::copy(&mut db_file, &mut zip).map_err(AppError::from)?;

    zip.finish().map_err(|e| AppError::io(e.to_string()))?;

    Ok(BackupResult {
        path: path.display().to_string(),
    })
}

#[tauri::command]
pub fn backup_restore_zip(
    app: AppHandle,
    state: State<'_, DbState>,
    input: BackupPathInput,
) -> AppResult<BackupResult> {
    let path = if let Some(p) = input.path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let picked = app
            .dialog()
            .file()
            .add_filter("Backup ZIP", &["zip"])
            .blocking_pick_file();
        match picked {
            Some(fp) => fp
                .into_path()
                .map_err(|e| AppError::io(format!("resolve path: {e}")))?,
            None => return Err(AppError::cancelled("restore cancelled")),
        }
    };

    let file = File::open(&path).map_err(AppError::from)?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| AppError::parse(format!("invalid backup zip: {e}")))?;

    // Validate manifest if present
    if let Ok(mut entry) = archive.by_name(MANIFEST_ENTRY) {
        let mut buf = String::new();
        entry
            .read_to_string(&mut buf)
            .map_err(|e| AppError::io(e.to_string()))?;
        let manifest: Manifest = serde_json::from_str(&buf)
            .map_err(|e| AppError::parse(format!("invalid manifest: {e}")))?;
        if manifest.format != BACKUP_FORMAT {
            return Err(AppError::parse(format!(
                "unsupported backup format: {}",
                manifest.format
            )));
        }
    }

    let mut db_bytes = Vec::new();
    {
        let mut entry = archive.by_name(DB_ENTRY).map_err(|_| {
            AppError::parse(format!("backup zip missing {DB_ENTRY}"))
        })?;
        entry
            .read_to_end(&mut db_bytes)
            .map_err(|e| AppError::io(e.to_string()))?;
    }
    if db_bytes.len() < 100 {
        return Err(AppError::parse("backup database looks empty/corrupt"));
    }

    let staging = state.path.with_extension("db.restore-tmp");
    std::fs::write(&staging, &db_bytes).map_err(AppError::from)?;
    state.replace_from_file(&staging)?;
    let _ = std::fs::remove_file(&staging);

    Ok(BackupResult {
        path: path.display().to_string(),
    })
}
