//! Commands the user interface can invoke. Each one is a thin wrapper over
//! `vault_core::Vault`; streamed results go through a Tauri channel.

use std::path::PathBuf;

use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;
use tauri_plugin_dialog::DialogExt;
use vault_core::{
    Answer, AskEvent, AskRequest, Collection, CollectionSummary, Conversation, Document,
    IngestProgress, IngestReport, Message, RunRequest, RuntimeStatus, Settings, Vault, VaultError,
    WorkflowDefinition, WorkflowEvent, WorkflowRun,
};

/// An error as the user interface receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl From<VaultError> for CommandError {
    fn from(error: VaultError) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

impl CommandError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

type CommandResult<T> = Result<T, CommandError>;

// ----- runtime and settings -----------------------------------------------------------

#[tauri::command(rename_all = "snake_case")]
pub async fn runtime_status(vault: State<'_, Vault>) -> CommandResult<RuntimeStatus> {
    Ok(vault.runtime_status().await)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_settings(vault: State<'_, Vault>) -> CommandResult<Settings> {
    Ok(vault.settings().await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn save_settings(vault: State<'_, Vault>, settings: Settings) -> CommandResult<Settings> {
    Ok(vault.update_settings(settings).await?)
}

// ----- collections --------------------------------------------------------------------

#[tauri::command(rename_all = "snake_case")]
pub async fn list_collections(vault: State<'_, Vault>) -> CommandResult<Vec<CollectionSummary>> {
    Ok(vault.list_collections().await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn create_collection(vault: State<'_, Vault>, name: String) -> CommandResult<Collection> {
    Ok(vault.create_collection(&name).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn delete_collection(vault: State<'_, Vault>, id: String) -> CommandResult<()> {
    Ok(vault.delete_collection(&id).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_documents(vault: State<'_, Vault>, id: String) -> CommandResult<Vec<Document>> {
    Ok(vault.list_documents(&id).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn delete_document(
    vault: State<'_, Vault>,
    collection_id: String,
    document_id: String,
) -> CommandResult<()> {
    Ok(vault.delete_document(&collection_id, &document_id).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn ingest(
    vault: State<'_, Vault>,
    id: String,
    path: String,
    on_event: Channel<IngestProgress>,
) -> CommandResult<IngestReport> {
    let mut send = |progress: IngestProgress| {
        let _ = on_event.send(progress);
    };
    Ok(vault.ingest(&id, &PathBuf::from(path), &mut send).await?)
}

// ----- answers ------------------------------------------------------------------------

#[tauri::command(rename_all = "snake_case")]
pub async fn ask(
    vault: State<'_, Vault>,
    request: AskRequest,
    on_event: Channel<AskEvent>,
) -> CommandResult<Answer> {
    let mut send = |event: AskEvent| {
        let _ = on_event.send(event);
    };
    Ok(vault.ask(request, &mut send).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_conversations(vault: State<'_, Vault>) -> CommandResult<Vec<Conversation>> {
    Ok(vault.list_conversations().await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn conversation_messages(
    vault: State<'_, Vault>,
    id: String,
) -> CommandResult<Vec<Message>> {
    Ok(vault.messages(&id).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn delete_conversation(vault: State<'_, Vault>, id: String) -> CommandResult<()> {
    Ok(vault.delete_conversation(&id).await?)
}

// ----- workflows ----------------------------------------------------------------------

#[tauri::command(rename_all = "snake_case")]
pub async fn list_workflows(vault: State<'_, Vault>) -> CommandResult<Vec<WorkflowDefinition>> {
    Ok(vault.workflows())
}

#[tauri::command(rename_all = "snake_case")]
pub async fn run_workflow(
    vault: State<'_, Vault>,
    request: RunRequest,
    on_event: Channel<WorkflowEvent>,
) -> CommandResult<WorkflowRun> {
    let mut send = |event: WorkflowEvent| {
        let _ = on_event.send(event);
    };
    Ok(vault.run_workflow(request, &mut send).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_runs(vault: State<'_, Vault>) -> CommandResult<Vec<WorkflowRun>> {
    Ok(vault.list_runs().await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_run(vault: State<'_, Vault>, id: String) -> CommandResult<WorkflowRun> {
    Ok(vault.run(&id).await?)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn delete_run(vault: State<'_, Vault>, id: String) -> CommandResult<()> {
    Ok(vault.delete_run(&id).await?)
}

// ----- desktop helpers ----------------------------------------------------------------

/// Let the user choose a folder; `None` when they cancel.
#[tauri::command(rename_all = "snake_case")]
pub async fn pick_folder(app: tauri::AppHandle) -> CommandResult<Option<String>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let folder = rx
        .await
        .map_err(|_| CommandError::new("dialog", "the folder picker closed unexpectedly"))?;
    match folder {
        None => Ok(None),
        Some(path) => path
            .into_path()
            .map(|p| Some(p.display().to_string()))
            .map_err(|e| CommandError::new("dialog", e.to_string())),
    }
}

/// Show a file in the system file manager.
#[tauri::command(rename_all = "snake_case")]
pub async fn reveal_path(path: String) -> CommandResult<()> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err(CommandError::new(
            "not_found",
            format!("{} no longer exists", path.display()),
        ));
    }
    tauri_plugin_opener::reveal_item_in_dir(&path)
        .map_err(|e| CommandError::new("opener", e.to_string()))
}

/// Fixed here, so the interface cannot ask for another address.
const SPONSOR_PAGE: &str = "https://github.com/sponsors/TrungPQ15";

/// Open the sponsor page in the browser. The app hands over the address and sends nothing itself.
#[tauri::command(rename_all = "snake_case")]
pub async fn open_sponsor_page() -> CommandResult<()> {
    tauri_plugin_opener::open_url(SPONSOR_PAGE, None::<&str>)
        .map_err(|e| CommandError::new("browser", e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_errors_keep_their_code_and_message() {
        let error: CommandError = VaultError::InvalidInput("the question is empty".into()).into();
        assert_eq!(error.code, "invalid_input");
        assert_eq!(error.message, "the question is empty");
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["code"], "invalid_input");
    }

    #[tokio::test]
    async fn revealing_a_missing_file_is_reported() {
        let error = reveal_path("/definitely/missing/file.md".into())
            .await
            .unwrap_err();
        assert_eq!(error.code, "not_found");
    }
}
