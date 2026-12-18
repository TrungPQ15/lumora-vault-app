//! Data exchanged with the desktop shell.
//!
//! These mirror the serialised records of `vault-core`; the engine itself
//! cannot be compiled to WebAssembly, so the UI keeps its own copies.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    pub size: u64,
    pub family: Option<String>,
    pub parameter_size: Option<String>,
    pub embedding: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RuntimeStatus {
    pub reachable: bool,
    pub url: String,
    pub models: Vec<ModelInfo>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub chat_model: String,
    pub embedding_model: String,
    pub top_k: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CollectionSummary {
    pub id: String,
    pub name: String,
    pub embedding_model: String,
    pub created_at: String,
    pub document_count: i64,
    pub chunk_count: i64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub embedding_model: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Document {
    pub id: String,
    pub collection_id: String,
    pub path: String,
    pub title: String,
    pub bytes: i64,
    pub chunk_count: i64,
    pub ingested_at: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IngestProgress {
    pub total: usize,
    pub processed: usize,
    pub current: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IngestFailure {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IngestReport {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub removed: usize,
    pub chunks: usize,
    pub failed: Vec<IngestFailure>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub collection_id: Option<String>,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Citation {
    pub index: u32,
    pub document_id: String,
    pub title: String,
    pub path: String,
    pub excerpt: String,
    pub score: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub role: Role,
    pub content: String,
    pub citations: Vec<Citation>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AskRequest {
    pub question: String,
    pub collection_id: Option<String>,
    pub conversation_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Answer {
    pub conversation_id: String,
    pub message: Message,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AskEvent {
    Sources { citations: Vec<Citation> },
    Token { text: String },
    Done { answer: Answer },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AgentStep {
    pub id: String,
    pub role: String,
    pub goal: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WorkflowDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub steps: Vec<AgentStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StepResult {
    pub index: usize,
    pub step_id: String,
    pub role: String,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WorkflowRun {
    pub id: String,
    pub workflow_id: String,
    pub collection_id: Option<String>,
    pub input: String,
    pub model: String,
    pub status: RunStatus,
    pub error: Option<String>,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub steps: Vec<StepResult>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RunRequest {
    pub workflow_id: String,
    pub input: String,
    pub collection_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowEvent {
    RunStarted {
        run_id: String,
        steps: usize,
    },
    StepStarted {
        index: usize,
        step_id: String,
        role: String,
    },
    Token {
        index: usize,
        text: String,
    },
    StepFinished {
        index: usize,
        step_id: String,
    },
    RunFinished {
        run_id: String,
        status: RunStatus,
        error: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_streamed_events() {
        let event: AskEvent = serde_json::from_str(r#"{"type":"token","text":"Hel"}"#).unwrap();
        assert_eq!(event, AskEvent::Token { text: "Hel".into() });
        let event: WorkflowEvent = serde_json::from_str(
            r#"{"type":"run_finished","run_id":"r","status":"failed","error":"boom"}"#,
        )
        .unwrap();
        assert!(matches!(
            event,
            WorkflowEvent::RunFinished {
                status: RunStatus::Failed,
                ..
            }
        ));
    }
}
