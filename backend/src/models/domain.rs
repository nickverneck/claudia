use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    Gemini,
    Claude,
    Codex,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub path: PathBuf,
    pub preview_port: Option<u16>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub id: Uuid,
    pub project: Option<Uuid>,
    pub agent: AgentKind,
    pub prompt: String,
    pub interactive: bool,
    pub cwd: PathBuf,
}

#[derive(Serialize)]
pub struct WsEvent {
    pub kind: String,
    pub ts: i64,
    pub data: String,
    pub source: String,
}
