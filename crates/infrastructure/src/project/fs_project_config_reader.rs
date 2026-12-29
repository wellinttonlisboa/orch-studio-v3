//! Filesystem [`ProjectConfigReader`].

use std::path::Path;
use std::sync::Arc;

use application::project::ports::{
    BrokenConfig, GitChoicesRepository, ProjectConfigReader, ProjectConfigSnapshot,
};
use application::shared::ports::PortError;
use domain::{
    ConstitutionSource, GitChoices, PROJECT_DIR, ProjectPath, SpecKitPresence, WorkspaceLayout,
};
use serde::Deserialize;

const PROJECT_TOML: &str = "project.toml";
const PROJECT_JSON: &str = "project.json";
const CONSTITUTION_MD: &str = "constitution.md";
const VAULT_SECRETS: &str = "vault/secrets.json";

/// Reads `.code/project.toml` and layout markers.
#[derive(Clone)]
pub struct FsProjectConfigReader {
    git: Arc<dyn GitChoicesRepository>,
}

#[derive(Debug, Deserialize)]
struct LegacyProjectJsonFile {
    version: u32,
    project_id: String,
}

impl FsProjectConfigReader {
    /// Reads the Git choices from where they are kept.
    #[must_use]
    pub const fn new(git: Arc<dyn GitChoicesRepository>) -> Self {
        Self { git }
    }

    async fn path_is_file(root: &Path, relative: &str) -> bool {
        tokio::fs::metadata(root.join(relative)).await.is_ok_and(|meta| meta.is_file())
    }

    async fn path_is_dir(root: &Path, relative: &str) -> bool {
        tokio::fs::metadata(root.join(relative)).await.is_ok_and(|meta| meta.is_dir())
    }

    async fn detect_spec_kit(root: &Path) -> SpecKitPresence {
        let has_specify = Self::path_is_file(root, ".specify/memory/constitution.md").await;
        let has_specs = Self::path_is_dir(root, "specs").await;
        SpecKitPresence::new(has_specify, has_specs)
    }

    /// Line of the error in the file. None when it is written well, with a value that is not.
    async fn broken_line(root: &Path) -> Option<usize> {
        let path = root.join(PROJECT_DIR).join(PROJECT_TOML);
        let text = tokio::fs::read_to_string(path).await.ok()?;
        let error = toml::from_str::<toml::Table>(&text).err()?;
        let before = text.get(..error.span()?.start)?;
        Some(before.matches('\n').count() + 1)
    }

    async fn legacy_json_valid(root: &Path) -> bool {
        let path = root.join(PROJECT_DIR).join(PROJECT_JSON);
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return false;
        };
        serde_json::from_slice::<LegacyProjectJsonFile>(&bytes)
            .is_ok_and(|parsed| parsed.version > 0 && !parsed.project_id.trim().is_empty())
    }
}

#[async_trait::async_trait]
impl ProjectConfigReader for FsProjectConfigReader {
    async fn read(&self, root: &ProjectPath) -> Result<ProjectConfigSnapshot, PortError> {
        let path = Path::new(root.as_str());
        let spec_kit = Self::detect_spec_kit(path).await;
        let has_constitution_file =
            Self::path_is_file(path, &format!("{PROJECT_DIR}/{CONSTITUTION_MD}")).await;

        let has_toml = Self::path_is_file(path, &format!("{PROJECT_DIR}/{PROJECT_TOML}")).await;
        // A project with an error in its file still shows, and tells it.
        let (git, broken) = match self.git.load(Some(root)).await {
            Ok(git) => (git, None),
            Err(PortError::Validation(_)) => {
                (GitChoices::default(), Some(BrokenConfig { line: Self::broken_line(path).await }))
            }
            Err(error) => return Err(error),
        };
        let general_git = self.git.load(None).await?;
        let json_valid = Self::legacy_json_valid(path).await;
        let has_project_file = has_toml || json_valid;

        let constitution_source = if has_constitution_file {
            Some(ConstitutionSource::Project)
        } else if spec_kit.has_specify_constitution() {
            Some(ConstitutionSource::SpecKit)
        } else {
            None
        };

        let layout = WorkspaceLayout::new(
            has_project_file,
            has_constitution_file,
            spec_kit,
            constitution_source,
        );

        Ok(ProjectConfigSnapshot::new(layout, git, general_git).with_broken(broken))
    }

    async fn mcp_config_valid(&self, root: &ProjectPath) -> Result<bool, PortError> {
        let path = Path::new(root.as_str()).join(PROJECT_DIR).join("mcp/servers.json");
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return Ok(true);
        };
        Ok(serde_json::from_slice::<serde_json::Value>(&bytes).is_ok())
    }

    async fn vault_secret_count(&self, root: &ProjectPath) -> Result<u32, PortError> {
        let path = Path::new(root.as_str()).join(PROJECT_DIR).join(VAULT_SECRETS);
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return Ok(0);
        };
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("invalid vault secrets file: {e}")))?;
        let count = match value {
            serde_json::Value::Object(map) => map.len(),
            serde_json::Value::Array(items) => items.len(),
            _ => 0,
        };
        Ok(u32::try_from(count).unwrap_or(0))
    }
}
