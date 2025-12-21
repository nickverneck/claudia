use crate::models::domain::{Project, SessionConfig};
use std::path::PathBuf;

#[derive(Clone, Default)]
pub struct Storage {
    base: PathBuf,
}

impl Storage {
    pub fn new(base: PathBuf) -> Self {
        Self { base }
    }

    fn projects_path(&self) -> PathBuf {
        self.base.join("projects.json")
    }
    fn sessions_path(&self) -> PathBuf {
        self.base.join("sessions.json")
    }

    pub fn load_projects(&self) -> anyhow::Result<Vec<Project>> {
        let path = self.projects_path();
        if !path.exists() {
            return Ok(vec![]);
        }
        let bytes = std::fs::read(path)?;
        let items: Vec<Project> = serde_json::from_slice(&bytes)?;
        Ok(items)
    }

    pub fn save_projects(&self, items: &[Project]) -> anyhow::Result<()> {
        let path = self.projects_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_vec_pretty(items)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    pub fn load_sessions(&self) -> anyhow::Result<Vec<SessionConfig>> {
        let path = self.sessions_path();
        if !path.exists() {
            return Ok(vec![]);
        }
        let bytes = std::fs::read(path)?;
        let items: Vec<SessionConfig> = serde_json::from_slice(&bytes)?;
        Ok(items)
    }

    pub fn save_sessions(&self, items: &[SessionConfig]) -> anyhow::Result<()> {
        let path = self.sessions_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_vec_pretty(items)?;
        std::fs::write(path, data)?;
        Ok(())
    }
}
