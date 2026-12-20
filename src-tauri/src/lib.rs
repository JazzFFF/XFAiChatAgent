mod commands;
mod db;
mod error;
mod local_api;
mod plugins;
mod providers;
mod vault;

pub use error::{codes, AppError, AppResult};

use error::AppError as Err;
use tauri::Manager;

/// Demo command proving structured AppError IPC (safe to remove later).
#[tauri::command]
fn greet(name: &str) -> AppResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(Err::validation("name must not be empty"));
    }
    Ok(format!(
        "Hello, {trimmed}! You've been greeted from Rust!"
    ))
}

/// Returns a sample structured error for frontend mapping tests.
#[tauri::command]
fn error_sample(code: Option<String>) -> AppResult<()> {
    let code = code.unwrap_or_else(|| codes::NETWORK.to_string());
    match code.as_str() {
        c if c == codes::AUTH => Err(Err::auth("invalid API key (sample)")),
        c if c == codes::NO_PROVIDER => Err(Err::no_provider("no provider configured (sample)")),
        c if c == codes::VALIDATION => Err(Err::validation("sample validation failure")),
        _ => Err(Err::network("sample network failure — retryable")),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let state = db::init(app.handle()).map_err(|e| e.to_string())?;
            let vault = vault::Vault::new(
                app.path()
                    .app_data_dir()
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            app.manage(state);
            app.manage(vault);
            app.manage(commands::chat::ChatRuntime::new());
            app.manage(local_api::LocalApiRuntime::new());
            local_api::maybe_autostart(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            error_sample,
            db::db_health,
            commands::conversation::folder_list,
            commands::conversation::folder_create,
            commands::conversation::folder_update,
            commands::conversation::folder_delete,
            commands::conversation::conversation_list,
            commands::conversation::conversation_get,
            commands::conversation::conversation_create,
            commands::conversation::conversation_update,
            commands::conversation::conversation_delete,
            commands::conversation::conversation_set_params,
            commands::provider::provider_list,
            commands::provider::provider_upsert,
            commands::provider::provider_delete,
            commands::provider::provider_set_key,
            commands::provider::provider_clear_key,
            commands::provider::provider_test,
            commands::model::model_list,
            commands::model::model_refresh,
            commands::chat::chat_start,
            commands::chat::chat_stop,
            commands::message::message_list,
            commands::message::message_update,
            commands::message::message_delete,
            commands::message::message_resend,
            commands::message::message_branch,
            commands::message::message_siblings,
            commands::message::conversation_set_leaf,
            commands::attachment::attachment_add,
            commands::attachment::attachment_list,
            commands::attachment::attachment_delete,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::search::web_search,
            commands::stt::stt_transcribe,
            commands::plugin::plugin_list,
            commands::plugin::plugin_set_enabled,
            commands::plugin::plugin_import_json,
            commands::plugin::plugin_delete,
            commands::plugin::conversation_plugins_get,
            commands::plugin::conversation_plugins_set,
            commands::app_lock::app_lock_status,
            commands::app_lock::app_lock_set_password,
            commands::app_lock::app_lock_verify,
            commands::app_lock::app_lock_clear,
            local_api::local_api_status,
            local_api::local_api_set_enabled,
            local_api::local_api_regenerate_token,
            commands::export::export_markdown,
            commands::export::export_json,
            commands::export::export_message_markdown,
            commands::export::export_pdf,
            commands::export::import_conversation,
            commands::chatgpt::import_chatgpt,
            commands::history_import::import_history,
            commands::backup::backup_export_zip,
            commands::backup::backup_restore_zip,
            commands::prompt::prompt_list,
            commands::prompt::prompt_categories,
            commands::prompt::prompt_upsert,
            commands::prompt::prompt_delete,
            commands::prompt::prompt_delete_category,
            commands::prompt::prompt_render,
            commands::character::character_list,
            commands::character::character_upsert,
            commands::character::character_delete,
            commands::character::conversation_apply_character,
            commands::tag::tag_list,
            commands::tag::tag_upsert,
            commands::tag::tag_delete,
            commands::tag::conversation_tags_get,
            commands::tag::conversation_tags_set,
            commands::summary::conversation_summarize,
            commands::summary::conversation_get_summary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
