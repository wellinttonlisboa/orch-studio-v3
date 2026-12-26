//! [`SessionRecords`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::shared::safe_project_path::atomic_write;

const FILE: &str = "mcp_sessions.json";

/// What is not secret about a session.
#[derive(Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub issuer: String,
    pub token_endpoint: String,
    pub revocation_endpoint: Option<String>,
    pub signed_in_at_unix_ms: i64,
    pub expires_at_unix_ms: Option<i64>,
    pub renews: bool,
}

/// Sessions by server address, in the configuration folder of this machine.
pub struct SessionRecords {
    path: PathBuf,
    writing: Mutex<()>,
}

impl SessionRecords {
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE), writing: Mutex::new(()) }
    }

    pub async fn find(&self, address: &str) -> Option<SessionRecord> {
        self.load().await.remove(address)
    }

    /// `None` removes the record.
    pub async fn set(&self, address: &str, record: Option<SessionRecord>) -> Result<(), PortError> {
        let _writing = self.writing.lock().await;
        let mut all = self.load().await;
        match record {
            Some(record) => drop(all.insert(address.to_owned(), record)),
            None => drop(all.remove(address)),
        }
        let bytes = serde_json::to_vec_pretty(&all)
            .map_err(|error| PortError::Repository(error.to_string()))?;
        atomic_write(&self.path, &bytes).await
    }

    async fn load(&self) -> BTreeMap<String, SessionRecord> {
        let bytes = tokio::fs::read(&self.path).await.unwrap_or_default();
        serde_json::from_slice(&bytes).unwrap_or_default()
    }
}
