//! Lumora Vault desktop shell: opens the vault in the app data folder and
//! exposes it to the Leptos interface through Tauri commands.

mod commands;

use tauri::Manager;
use vault_core::{Vault, VaultConfig, config::DEFAULT_OLLAMA_URL};

/// Environment variable that points the app at another Ollama address.
const OLLAMA_URL_ENV: &str = "LUMORA_VAULT_OLLAMA_URL";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let ollama_url =
                std::env::var(OLLAMA_URL_ENV).unwrap_or_else(|_| DEFAULT_OLLAMA_URL.to_owned());
            let config = VaultConfig::new(data_dir).with_ollama_url(ollama_url);
            let vault = tauri::async_runtime::block_on(Vault::open(&config))?;
            app.manage(vault);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::runtime_status,
            commands::get_settings,
            commands::save_settings,
            commands::list_collections,
            commands::create_collection,
            commands::delete_collection,
            commands::list_documents,
            commands::delete_document,
            commands::ingest,
            commands::ask,
            commands::list_conversations,
            commands::conversation_messages,
            commands::delete_conversation,
            commands::list_workflows,
            commands::run_workflow,
            commands::list_runs,
            commands::get_run,
            commands::delete_run,
            commands::pick_folder,
            commands::reveal_path,
            commands::open_sponsor_page,
        ])
        .run(tauri::generate_context!())
        .expect("Lumora Vault failed to start");
}
