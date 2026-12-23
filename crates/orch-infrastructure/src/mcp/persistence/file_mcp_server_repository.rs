//! File-backed [`McpServerRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::mcp::ports::McpServerRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    McpServerConfig, McpServerId, McpServerScope, McpTransport, ProjectId,
};

use super::global_mcp_paths::global_mcp_file;
use super::mcp_stored_schema::{StoredMcpFile, StoredMcpServer};

const ORCH_DIR: &str = ".orch-v3";
const MCP_PROJECT_FILE: &str = "mcp/servers.json";

/// Loads global servers from `~/.orch-v3/mcp.json` and project servers from `.orch-v3/mcp/servers.json`.
pub struct FileMcpServerRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileMcpServerRepository {
    /// Creates the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn project_file(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(MCP_PROJECT_FILE)
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }

    fn path_for_scope(scope: &McpServerScope) -> Result<PathBuf, PortError> {
        match scope {
            McpServerScope::Global => Ok(global_mcp_file()),
            McpServerScope::Project(_) => Err(PortError::Repository(
                "project scope path requires project root".into(),
            )),
        }
    }

    async fn load_file(path: &Path) -> Result<StoredMcpFile, PortError> {
        if !path.exists() {
            return Ok(StoredMcpFile::default());
        }
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))
    }

    async fn persist_file(path: &Path, file: &StoredMcpFile) -> Result<(), PortError> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }
        let bytes = serde_json::to_vec_pretty(file)
            .map_err(|e| PortError::Repository(format!("encode mcp file: {e}")))?;
        tokio::fs::write(path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }

    fn stored_from_config(config: &McpServerConfig) -> StoredMcpServer {
        let (scope_kind, project_id) = match config.scope() {
            McpServerScope::Global => ("global", None),
            McpServerScope::Project(id) => ("project", Some(id.as_str().to_owned())),
        };
        let (transport_kind, command, args, env, url, headers) = match config.transport() {
            McpTransport::Stdio { command, args, env } => {
                ("stdio", Some(command.clone()), args.clone(), env.clone(), None, vec![])
            }
            McpTransport::Http { url, headers } => {
                ("http", None, vec![], vec![], Some(url.clone()), headers.clone())
            }
        };
        StoredMcpServer {
            id: config.id().as_str().to_owned(),
            display_name: config.display_name().to_owned(),
            scope_kind: scope_kind.to_owned(),
            project_id,
            enabled: config.enabled(),
            transport_kind: transport_kind.to_owned(),
            command,
            args,
            env,
            url,
            headers,
        }
    }

    fn config_from_stored(row: StoredMcpServer) -> Result<McpServerConfig, PortError> {
        let id = McpServerId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let scope = match row.scope_kind.as_str() {
            "global" => McpServerScope::Global,
            "project" => {
                let raw = row
                    .project_id
                    .ok_or_else(|| PortError::Repository("missing project_id".into()))?;
                McpServerScope::Project(
                    ProjectId::new(raw).map_err(|e| PortError::Repository(e.to_string()))?,
                )
            }
            other => {
                return Err(PortError::Repository(format!("unknown scope kind: {other}")));
            }
        };
        let transport = match row.transport_kind.as_str() {
            "stdio" => McpTransport::Stdio {
                command: row.command.unwrap_or_default(),
                args: row.args,
                env: row.env,
            },
            "http" => McpTransport::Http { url: row.url.unwrap_or_default(), headers: row.headers },
            other => {
                return Err(PortError::Repository(format!("unknown transport kind: {other}")));
            }
        };
        McpServerConfig::new(id, row.display_name, scope, transport, row.enabled)
            .map_err(|e| PortError::Repository(e.to_string()))
    }

    async fn load_scope(&self, scope: &McpServerScope) -> Result<StoredMcpFile, PortError> {
        let path = match scope {
            McpServerScope::Global => Self::path_for_scope(scope)?,
            McpServerScope::Project(project_id) => {
                let root = self.project_root(project_id).await?;
                Self::project_file(&root)
            }
        };
        Self::load_file(&path).await
    }

    async fn persist_scope(
        &self,
        scope: &McpServerScope,
        file: &StoredMcpFile,
    ) -> Result<(), PortError> {
        let path = match scope {
            McpServerScope::Global => Self::path_for_scope(scope)?,
            McpServerScope::Project(project_id) => {
                let root = self.project_root(project_id).await?;
                Self::project_file(&root)
            }
        };
        Self::persist_file(&path, file).await
    }
}

#[async_trait::async_trait]
impl McpServerRepository for FileMcpServerRepository {
    async fn list(&self, scope: &McpServerScope) -> Result<Vec<McpServerConfig>, PortError> {
        let file = self.load_scope(scope).await?;
        file.servers.into_iter().map(Self::config_from_stored).collect()
    }

    async fn get(
        &self,
        scope: &McpServerScope,
        id: &McpServerId,
    ) -> Result<Option<McpServerConfig>, PortError> {
        let file = self.load_scope(scope).await?;
        let found = file.servers.into_iter().find(|row| row.id == id.as_str());
        found.map(Self::config_from_stored).transpose()
    }

    async fn save(&self, config: &McpServerConfig) -> Result<(), PortError> {
        let scope = config.scope().clone();
        let mut file = self.load_scope(&scope).await?;
        let row = Self::stored_from_config(config);
        if let Some(idx) = file.servers.iter().position(|s| s.id == row.id) {
            file.servers[idx] = row;
        } else {
            file.servers.push(row);
        }
        self.persist_scope(&scope, &file).await
    }

    async fn delete(&self, scope: &McpServerScope, id: &McpServerId) -> Result<(), PortError> {
        let mut file = self.load_scope(scope).await?;
        let before = file.servers.len();
        file.servers.retain(|s| s.id != id.as_str());
        if file.servers.len() == before {
            return Ok(());
        }
        self.persist_scope(scope, &file).await
    }
}