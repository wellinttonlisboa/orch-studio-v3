//! File-backed [`McpCheckRepository`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use orch_application::mcp::ports::McpCheckRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    McpCheck, McpProbeFailure, McpProbeResult, McpServerConfig, McpServerScope, McpToolAccess,
    McpToolSummary,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

use crate::shared::safe_project_path::atomic_write;

const FILE: &str = "mcp_checks.json";

/// Keeps the checks in the configuration folder of this machine, never in a project.
pub struct FileMcpCheckRepository {
    path: PathBuf,
    writing: Mutex<()>,
}

#[derive(Clone, Serialize, Deserialize)]
struct StoredCheck {
    connection: String,
    checked_at_unix_ms: i64,
    failure: Option<String>,
    detail: Option<String>,
    tools: Vec<StoredTool>,
}

#[derive(Clone, Serialize, Deserialize)]
struct StoredTool {
    name: String,
    description: Option<String>,
    access: String,
}

type StoredChecks = BTreeMap<String, StoredCheck>;

impl FileMcpCheckRepository {
    /// Creates the adapter.
    #[must_use]
    pub fn new(config_dir: &std::path::Path) -> Self {
        Self { path: config_dir.join(FILE), writing: Mutex::new(()) }
    }

    /// An unreadable file only means that servers have to be checked again.
    async fn load(&self) -> StoredChecks {
        let bytes = tokio::fs::read(&self.path).await.unwrap_or_default();
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    async fn edit(&self, edit: impl FnOnce(&mut StoredChecks) + Send) -> Result<(), PortError> {
        let _writing = self.writing.lock().await;
        let mut checks = self.load().await;
        edit(&mut checks);
        let bytes = serde_json::to_vec_pretty(&checks)
            .map_err(|error| PortError::Repository(error.to_string()))?;
        atomic_write(&self.path, &bytes).await
    }
}

#[async_trait::async_trait]
impl McpCheckRepository for FileMcpCheckRepository {
    async fn find(&self, server: &McpServerConfig) -> Result<Option<McpCheck>, PortError> {
        let stored = self.load().await.remove(&key(server));
        Ok(stored.filter(|check| check.connection == connection(server)).map(restored))
    }

    async fn save(&self, server: &McpServerConfig, check: &McpCheck) -> Result<(), PortError> {
        let stored = StoredCheck {
            connection: connection(server),
            checked_at_unix_ms: check.checked_at_unix_ms,
            failure: check.result.failure_kind().map(|failure| failure.code().to_owned()),
            detail: check.result.detail().map(str::to_owned),
            tools: check
                .result
                .tools()
                .iter()
                .map(|tool| StoredTool {
                    name: tool.name().to_owned(),
                    description: tool.description().map(str::to_owned),
                    access: tool.access().as_str().to_owned(),
                })
                .collect(),
        };
        self.edit(|checks| drop(checks.insert(key(server), stored))).await
    }

    async fn forget(&self, server: &McpServerConfig) -> Result<(), PortError> {
        self.edit(|checks| drop(checks.remove(&key(server)))).await
    }
}

fn key(server: &McpServerConfig) -> String {
    match server.scope() {
        McpServerScope::Global => format!("global/{}", server.id().as_str()),
        McpServerScope::Project(id) => {
            format!("project:{}/{}", id.as_str(), server.id().as_str())
        }
    }
}

/// Fingerprint of the connection, which holds references and no secret.
fn connection(server: &McpServerConfig) -> String {
    format!("{:x}", Sha256::digest(format!("{:?}", server.transport())))
}

fn restored(stored: StoredCheck) -> McpCheck {
    let result = match stored.failure {
        // A failure this version does not know is still a failure.
        Some(code) => McpProbeResult::failure(
            McpProbeFailure::from_code(&code).unwrap_or(McpProbeFailure::Rejected),
            stored.detail.unwrap_or_default(),
        ),
        None => McpProbeResult::success(
            stored
                .tools
                .into_iter()
                .filter_map(|tool| {
                    let access = McpToolAccess::from_token(&tool.access);
                    McpToolSummary::new(tool.name, tool.description, access).ok()
                })
                .collect(),
        ),
    };
    McpCheck { result, checked_at_unix_ms: stored.checked_at_unix_ms }
}

#[cfg(test)]
mod tests {
    use orch_application::mcp::ports::McpCheckRepository;
    use orch_domain::{
        McpCheck, McpProbeFailure, McpProbeResult, McpServerConfig, McpServerId, McpServerScope,
        McpToolAccess, McpToolSummary, McpTransport,
    };

    use super::FileMcpCheckRepository;

    fn server(id: &str, url: &str) -> McpServerConfig {
        let transport = McpTransport::Http { url: url.to_owned(), headers: vec![] };
        let id = McpServerId::new(id).expect("id");
        McpServerConfig::new(id, "X", McpServerScope::Global, transport, true).expect("server")
    }

    #[tokio::test]
    async fn a_check_lasts_while_the_connection_stays_the_same() {
        let dir = tempfile::tempdir().expect("dir");
        let checks = FileMcpCheckRepository::new(dir.path());
        let tool = McpToolSummary::new("get", Some("Reads".to_owned()), McpToolAccess::Read);
        let result = McpProbeResult::success(vec![tool.expect("tool")]);
        let check = McpCheck { result, checked_at_unix_ms: 7 };
        checks.save(&server("a", "https://a.example"), &check).await.expect("save");
        let found = checks.find(&server("a", "https://a.example")).await.expect("find");
        assert_eq!(found, Some(check));
        assert!(checks.find(&server("a", "https://b.example")).await.expect("find").is_none());
        checks.forget(&server("a", "https://a.example")).await.expect("forget");
        assert!(checks.find(&server("a", "https://a.example")).await.expect("find").is_none());
    }

    #[tokio::test]
    async fn checks_saved_together_are_all_kept() {
        let dir = tempfile::tempdir().expect("dir");
        let checks = FileMcpCheckRepository::new(dir.path());
        let failure = McpProbeResult::failure(McpProbeFailure::TimedOut, "slow");
        let check = McpCheck { result: failure, checked_at_unix_ms: 1 };
        let servers: Vec<_> =
            (0..12).map(|n| server(&format!("s{n}"), "https://a.example")).collect();
        let saves = servers.iter().map(|server| checks.save(server, &check));
        for saved in futures::future::join_all(saves).await {
            saved.expect("save");
        }
        for server in &servers {
            assert_eq!(checks.find(server).await.expect("find"), Some(check.clone()));
        }
    }
}
