use crate::actors::websocket::AgentWs;
use crate::models::{
    domain::{AgentKind, SessionConfig},
    state::AppState,
};
use actix_web::{
    web::{self, Data, Json},
    HttpRequest, HttpResponse,
};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct StartSessionRequest {
    project_id: Option<Uuid>,
    agent: AgentKind,
    prompt: String,
    interactive: bool,
}

#[derive(Serialize)]
pub struct StartSessionResponse {
    session_id: Uuid,
}

pub async fn start_session(
    state: Data<AppState>,
    body: Json<StartSessionRequest>,
) -> actix_web::Result<Json<StartSessionResponse>> {
    let req = body.into_inner();
    let session_id = Uuid::new_v4();

    let cwd = if let Some(pid) = req.project_id {
        let guard = state.projects.lock();
        guard
            .get(&pid)
            .map(|p| p.path.clone())
            .unwrap_or_else(|| std::env::current_dir().unwrap())
    } else {
        std::env::current_dir().unwrap()
    };

    let config = SessionConfig {
        id: session_id,
        project: req.project_id,
        agent: req.agent,
        prompt: req.prompt,
        interactive: req.interactive,
        cwd,
    };

    {
        let mut guard = state.sessions.lock();
        guard.insert(session_id, config.clone());
    }
    // persist
    {
        let guard = state.sessions.lock();
        let list: Vec<SessionConfig> = guard.values().cloned().collect();
        if let Err(err) = state.storage.save_sessions(&list) {
            tracing::warn!("failed to save sessions: {err}");
        }
    }

    Ok(Json(StartSessionResponse { session_id }))
}

pub async fn ws_session_handler(
    req: HttpRequest,
    stream: web::Payload,
    state: Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, actix_web::Error> {
    let session_id = path.into_inner();
    let config = {
        let guard = state.sessions.lock();
        guard.get(&session_id).cloned()
    };

    if let Some(config) = config {
        ws::start(AgentWs::new(config, state.clone()), &req, stream)
    } else {
        Err(actix_web::error::ErrorNotFound("Session not found"))
    }
}
