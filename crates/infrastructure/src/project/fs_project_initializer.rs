//! Filesystem [`ProjectInitializer`] adapter.

use std::path::Path;
use std::process::Stdio;

use application::project::ports::{ProjectInitBootstrap, ProjectInitializer, ProjectRepairer};
use application::shared::ports::PortError;
use domain::{InitProjectRequest, PROJECT_DIR, ProjectPath};
use tokio::process::Command;

use crate::shared::previous_name::adopt_project_dir;

const PROJECT_FILE: &str = "project.toml";
const CONSTITUTION_FILE: &str = "constitution.md";
const BOARD_FILE: &str = "board.json";
const AGENTS_FILE: &str = "AGENTS.md";

/// Writes starter Code Studio workspace files.
#[derive(Clone)]
pub struct FsProjectInitializer;

/// Without choices about Git: the project follows the general ones and its own repository.
fn project_toml_template(project_id: &str) -> String {
    format!(
        r#"version = 3
project_id = "{project_id}"
"#
    )
}

fn constitution_md_template() -> &'static str {
    "# Project Constitution\n\nEngineering principles and delivery guardrails for this Code Studio workspace.\n"
}

impl FsProjectInitializer {
    async fn begin_repository(root: &Path) -> Result<(), PortError> {
        let output = Command::new("git")
            .arg("init")
            .current_dir(root)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .await
            .map_err(|e| PortError::Git(format!("git init: {e}")))?;
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(PortError::Git(format!("git init failed: {stderr}")))
    }

    async fn write_one(path: &Path, contents: &str) -> Result<(), PortError> {
        let (mut created, mut skipped) = (Vec::new(), Vec::new());
        Self::write_if_missing(path, contents.as_bytes(), &mut created, &mut skipped).await
    }

    async fn path_exists(path: &Path) -> Result<bool, PortError> {
        tokio::fs::try_exists(path)
            .await
            .map_err(|e| PortError::Io(format!("stat {}: {e}", path.display())))
    }

    async fn write_if_missing(
        path: &Path,
        contents: &[u8],
        created: &mut Vec<String>,
        skipped: &mut Vec<String>,
    ) -> Result<(), PortError> {
        if Self::path_exists(path).await? {
            skipped.push(path.display().to_string());
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir {}: {e}", parent.display())))?;
        }
        tokio::fs::write(path, contents)
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
        created.push(path.display().to_string());
        Ok(())
    }

    fn agents_md_template() -> &'static str {
        "# AGENTS.md\n\nCode Studio v3 project rules and conventions for AI agents.\n"
    }
}

#[async_trait::async_trait]
impl ProjectInitializer for FsProjectInitializer {
    async fn initialize(
        &self,
        request: &InitProjectRequest,
    ) -> Result<ProjectInitBootstrap, PortError> {
        let root = Path::new(request.path().as_str());
        let meta = tokio::fs::metadata(root)
            .await
            .map_err(|e| PortError::unreadable("project.not_a_folder", e))?;
        if !meta.is_dir() {
            return Err(PortError::invalid("project.not_a_folder", ""));
        }

        adopt_project_dir(root)?;

        let mut created_files = Vec::new();
        let mut skipped_files = Vec::new();

        let project_toml = project_toml_template(request.project_id());
        let project_bytes = project_toml.into_bytes();

        let board_bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "project_id": request.project_id(),
            "cards": [],
        }))
        .map_err(|e| PortError::Io(format!("serialize board.json: {e}")))?;

        let project_dir = root.join(PROJECT_DIR);
        Self::write_if_missing(
            &project_dir.join(PROJECT_FILE),
            &project_bytes,
            &mut created_files,
            &mut skipped_files,
        )
        .await?;
        Self::write_if_missing(
            &project_dir.join(BOARD_FILE),
            &board_bytes,
            &mut created_files,
            &mut skipped_files,
        )
        .await?;
        Self::write_if_missing(
            &project_dir.join(CONSTITUTION_FILE),
            constitution_md_template().as_bytes(),
            &mut created_files,
            &mut skipped_files,
        )
        .await?;
        Self::write_if_missing(
            &root.join(AGENTS_FILE),
            Self::agents_md_template().as_bytes(),
            &mut created_files,
            &mut skipped_files,
        )
        .await?;

        let mut git_initialized = false;
        let has_git = Self::path_exists(&root.join(".git")).await?;
        if request.init_git() && !has_git {
            Self::begin_repository(root).await?;
            git_initialized = true;
        }

        Ok(ProjectInitBootstrap { created_files, skipped_files, git_initialized })
    }
}

#[async_trait::async_trait]
impl ProjectRepairer for FsProjectInitializer {
    async fn create_agent_rules(&self, root: &ProjectPath) -> Result<(), PortError> {
        let path = Path::new(root.as_str()).join(AGENTS_FILE);
        Self::write_one(&path, Self::agents_md_template()).await
    }

    async fn create_constitution(&self, root: &ProjectPath) -> Result<(), PortError> {
        let path = Path::new(root.as_str()).join(PROJECT_DIR).join(CONSTITUTION_FILE);
        Self::write_one(&path, constitution_md_template()).await
    }

    async fn create_repository(&self, root: &ProjectPath) -> Result<(), PortError> {
        let root = Path::new(root.as_str());
        if Self::path_exists(&root.join(".git")).await? {
            return Ok(());
        }
        Self::begin_repository(root).await
    }
}
