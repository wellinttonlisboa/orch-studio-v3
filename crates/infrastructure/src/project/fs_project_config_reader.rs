//! Filesystem [`ProjectConfigReader`].

use std::path::Path;

use application::project::ports::{ProjectConfigReader, ProjectConfigSnapshot};
use application::shared::ports::PortError;
use domain::{
    ConstitutionSource, PROJECT_DIR, ProjectGitPolicy, ProjectPath, SpecKitPresence,
    WorkspaceLayout,
};
use serde::Deserialize;

const PROJECT_TOML: &str = "project.toml";
const PROJECT_JSON: &str = "project.json";
const CONSTITUTION_MD: &str = "constitution.md";
const VAULT_SECRETS: &str = "vault/secrets.json";

/// Reads `.code/project.toml` and layout markers.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsProjectConfigReader;

#[derive(Debug, Deserialize)]
struct ProjectTomlGitSection {
    default_remote: Option<String>,
    default_base_branch: Option<String>,
    #[serde(default)]
    card_base_branches: std::collections::BTreeMap<String, String>,
    branch_prefix: Option<String>,
    branch_naming: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProjectTomlFile {
    #[serde(default)]
    git: Option<ProjectTomlGitSection>,
}

#[derive(Debug, Deserialize)]
struct LegacyProjectJsonFile {
    version: u32,
    project_id: String,
}

impl FsProjectConfigReader {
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

    fn parse_git_policy(
        section: ProjectTomlGitSection,
    ) -> Result<Option<ProjectGitPolicy>, PortError> {
        let Some(base) = section.default_base_branch else {
            return Ok(None);
        };
        let remote = section.default_remote.unwrap_or_else(|| "origin".to_owned());
        let pairs: Vec<(String, String)> = section.card_base_branches.into_iter().collect();
        let policy = ProjectGitPolicy::new(
            remote,
            base,
            pairs,
            section.branch_prefix,
            section.branch_naming,
        )
        .map_err(PortError::rejected)?;
        Ok(Some(policy))
    }

    async fn read_project_toml(root: &Path) -> Result<(bool, Option<ProjectGitPolicy>), PortError> {
        let path = root.join(PROJECT_DIR).join(PROJECT_TOML);
        let Ok(bytes) = tokio::fs::read(&path).await else {
            return Ok((false, None));
        };
        let text = String::from_utf8(bytes)
            .map_err(|e| PortError::unreadable("project.invalid_config", e))?;
        let parsed: ProjectTomlFile = toml::from_str(&text)
            .map_err(|e| PortError::unreadable("project.invalid_config", e))?;
        let git_policy = match parsed.git {
            Some(section) => Self::parse_git_policy(section)?,
            None => None,
        };
        Ok((true, git_policy))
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

        let (toml_valid, git_policy) = Self::read_project_toml(path).await?;
        let json_valid = Self::legacy_json_valid(path).await;
        let project_toml_valid = toml_valid || json_valid;

        let constitution_source = if has_constitution_file {
            Some(ConstitutionSource::Project)
        } else if spec_kit.has_specify_constitution() {
            Some(ConstitutionSource::SpecKit)
        } else {
            None
        };

        let layout = WorkspaceLayout::new(
            project_toml_valid,
            has_constitution_file,
            spec_kit,
            constitution_source,
        );

        Ok(ProjectConfigSnapshot::new(layout, git_policy))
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
