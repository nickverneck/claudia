use crate::models::{
    domain::Project,
    state::AppState,
};
use actix_web::{
    web::{self, Data, Json},
    Responder,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateProjectRequest {
    name: String,
    path: Option<String>,
    git_url: Option<String>,
    preview_port: Option<u16>,
}

#[derive(Serialize)]
pub struct ProjectResponse {
    id: Uuid,
    name: String,
    path: String,
    preview_port: Option<u16>,
}

pub async fn list_projects(state: Data<AppState>) -> impl Responder {
    let guard = state.projects.lock();
    let list: Vec<Project> = guard.values().cloned().collect();
    Json(list)
}

pub async fn create_project(
    state: Data<AppState>,
    body: Json<CreateProjectRequest>,
) -> actix_web::Result<Json<ProjectResponse>> {
    let req = body.into_inner();
    let base = req
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("workspaces").join(&req.name));

    // Ensure directory exists
    std::fs::create_dir_all(&base).map_err(actix_web::error::ErrorInternalServerError)?;

    // Handle Git clone if URL is provided
    if let Some(git_url) = req.git_url {
        let output = tokio::process::Command::new("git")
            .arg("clone")
            .arg(&git_url)
            .arg(".")
            .current_dir(&base)
            .output()
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(actix_web::error::ErrorBadRequest(format!(
                "Git clone failed: {}",
                stderr
            )));
        }
    }

    let project = Project {
        id: Uuid::new_v4(),
        name: req.name,
        path: base.clone(),
        preview_port: req.preview_port,
    };
    {
        let mut guard = state.projects.lock();
        guard.insert(project.id, project.clone());
    }
    // persist
    {
        let guard = state.projects.lock();
        let list: Vec<Project> = guard.values().cloned().collect();
        if let Err(err) = state.storage.save_projects(&list) {
            tracing::warn!("failed to save projects: {err}");
        }
    }

    Ok(Json(ProjectResponse {
        id: project.id,
        name: project.name,
        path: base.display().to_string(),
        preview_port: project.preview_port,
    }))
}
