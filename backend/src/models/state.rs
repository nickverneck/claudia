use super::domain::{Project, SessionConfig};
use crate::storage::Storage;
use std::{collections::HashMap, sync::Arc};
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct AppState {
    pub projects: Arc<parking_lot::Mutex<HashMap<Uuid, Project>>>,
    pub sessions: Arc<parking_lot::Mutex<HashMap<Uuid, SessionConfig>>>,
    pub storage: Arc<Storage>,
}
