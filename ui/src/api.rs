//! Calls into the desktop shell through Tauri's `invoke` and channels.

use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::types::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke, catch)]
    async fn tauri_invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = Channel)]
    type TauriChannel;

    #[wasm_bindgen(constructor, js_namespace = ["window", "__TAURI__", "core"], js_class = "Channel")]
    fn new() -> TauriChannel;

    #[wasm_bindgen(method, setter = onmessage)]
    fn set_onmessage(this: &TauriChannel, handler: &js_sys::Function);
}

/// An error reported by the shell: `{ code, message }`.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl ApiError {
    fn from_js(value: JsValue) -> Self {
        serde_wasm_bindgen::from_value(value.clone()).unwrap_or_else(|_| Self {
            code: "unexpected".into(),
            message: value
                .as_string()
                .unwrap_or_else(|| "the app could not complete the request".into()),
        })
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

fn to_js<A: Serialize>(args: &A) -> ApiResult<JsValue> {
    args.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| ApiError {
            code: "encode".into(),
            message: e.to_string(),
        })
}

fn from_js<T: DeserializeOwned>(value: JsValue) -> ApiResult<T> {
    serde_wasm_bindgen::from_value(value).map_err(|e| ApiError {
        code: "decode".into(),
        message: e.to_string(),
    })
}

async fn call<T: DeserializeOwned, A: Serialize>(command: &str, args: &A) -> ApiResult<T> {
    let value = tauri_invoke(command, to_js(args)?)
        .await
        .map_err(ApiError::from_js)?;
    from_js(value)
}

/// Call a command that streams events through a channel passed as `on_event`.
async fn call_streaming<T, A, E>(
    command: &str,
    args: &A,
    mut on_event: impl FnMut(E) + 'static,
) -> ApiResult<T>
where
    T: DeserializeOwned,
    A: Serialize,
    E: DeserializeOwned + 'static,
{
    let channel = TauriChannel::new();
    let handler = Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
        if let Ok(event) = serde_wasm_bindgen::from_value::<E>(value) {
            on_event(event);
        }
    });
    channel.set_onmessage(handler.as_ref().unchecked_ref());
    let js_args = to_js(args)?;
    js_sys::Reflect::set(&js_args, &JsValue::from_str("on_event"), &channel).map_err(|_| {
        ApiError {
            code: "encode".into(),
            message: "could not attach the event channel".into(),
        }
    })?;
    let result = tauri_invoke(command, js_args)
        .await
        .map_err(ApiError::from_js);
    drop(handler);
    from_js(result?)
}

#[derive(Serialize)]
struct NoArgs {}

#[derive(Serialize)]
struct IdArg<'a> {
    id: &'a str,
}

// ----- runtime and settings ---------------------------------------------------------

pub async fn runtime_status() -> ApiResult<RuntimeStatus> {
    call("runtime_status", &NoArgs {}).await
}

pub async fn get_settings() -> ApiResult<Settings> {
    call("get_settings", &NoArgs {}).await
}

pub async fn save_settings(settings: &Settings) -> ApiResult<Settings> {
    #[derive(Serialize)]
    struct Args<'a> {
        settings: &'a Settings,
    }
    call("save_settings", &Args { settings }).await
}

// ----- collections ----------------------------------------------------------------

pub async fn list_collections() -> ApiResult<Vec<CollectionSummary>> {
    call("list_collections", &NoArgs {}).await
}

pub async fn create_collection(name: &str) -> ApiResult<Collection> {
    #[derive(Serialize)]
    struct Args<'a> {
        name: &'a str,
    }
    call("create_collection", &Args { name }).await
}

pub async fn delete_collection(id: &str) -> ApiResult<()> {
    call("delete_collection", &IdArg { id }).await
}

pub async fn list_documents(id: &str) -> ApiResult<Vec<Document>> {
    call("list_documents", &IdArg { id }).await
}

pub async fn delete_document(collection_id: &str, document_id: &str) -> ApiResult<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        collection_id: &'a str,
        document_id: &'a str,
    }
    call(
        "delete_document",
        &Args {
            collection_id,
            document_id,
        },
    )
    .await
}

pub async fn ingest(
    id: &str,
    path: &str,
    on_progress: impl FnMut(IngestProgress) + 'static,
) -> ApiResult<IngestReport> {
    #[derive(Serialize)]
    struct Args<'a> {
        id: &'a str,
        path: &'a str,
    }
    call_streaming("ingest", &Args { id, path }, on_progress).await
}

// ----- answers --------------------------------------------------------------------

pub async fn ask(
    request: &AskRequest,
    on_event: impl FnMut(AskEvent) + 'static,
) -> ApiResult<Answer> {
    #[derive(Serialize)]
    struct Args<'a> {
        request: &'a AskRequest,
    }
    call_streaming("ask", &Args { request }, on_event).await
}

pub async fn list_conversations() -> ApiResult<Vec<Conversation>> {
    call("list_conversations", &NoArgs {}).await
}

pub async fn conversation_messages(id: &str) -> ApiResult<Vec<Message>> {
    call("conversation_messages", &IdArg { id }).await
}

pub async fn delete_conversation(id: &str) -> ApiResult<()> {
    call("delete_conversation", &IdArg { id }).await
}

// ----- workflows ------------------------------------------------------------------

pub async fn list_workflows() -> ApiResult<Vec<WorkflowDefinition>> {
    call("list_workflows", &NoArgs {}).await
}

pub async fn run_workflow(
    request: &RunRequest,
    on_event: impl FnMut(WorkflowEvent) + 'static,
) -> ApiResult<WorkflowRun> {
    #[derive(Serialize)]
    struct Args<'a> {
        request: &'a RunRequest,
    }
    call_streaming("run_workflow", &Args { request }, on_event).await
}

pub async fn list_runs() -> ApiResult<Vec<WorkflowRun>> {
    call("list_runs", &NoArgs {}).await
}

pub async fn get_run(id: &str) -> ApiResult<WorkflowRun> {
    call("get_run", &IdArg { id }).await
}

pub async fn delete_run(id: &str) -> ApiResult<()> {
    call("delete_run", &IdArg { id }).await
}

// ----- desktop helpers ------------------------------------------------------------

/// Ask the user to pick a folder; `None` when they cancel.
pub async fn pick_folder() -> ApiResult<Option<String>> {
    call("pick_folder", &NoArgs {}).await
}

/// Show a file in the system file manager.
pub async fn reveal_path(path: &str) -> ApiResult<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        path: &'a str,
    }
    call("reveal_path", &Args { path }).await
}

/// Open the sponsor page in the browser.
pub async fn open_sponsor_page() -> ApiResult<()> {
    call("open_sponsor_page", &NoArgs {}).await
}
