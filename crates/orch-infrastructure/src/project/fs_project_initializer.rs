//! Filesystem [`ProjectInitializer`] adapter.

use std::path::Path;
use std::process::Stdio;

use orch_application::project::ports::{ProjectInitBootstrap, ProjectInitializer};
use orch_application::shared::ports::PortError;
use orch_domain::InitProjectRequest;
use serde::Serialize;
use tokio::process::Command;

const ORCH_DIR: &str = ".orch-v3";
const PROJECT_FILE: &str = "project.json";
const BOARD_FILE: &str = "board.json";
const AGENTS_FILE: &str = "AGENTS.md";

/// Writes starter Orch v3 workspace files.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsProjectInitializer;

#[derive(Serialize)]
struct ProjectFileSchema {
    project_id: String,
    version: u32,
}

impl FsProjectInitializer {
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
        "# AGENTS.md\n\nOrch Studio v3 project rules and conventions for AI agents.\n"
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
            .map_err(|e| PortError::Validation(format!("path is not a directory: {e}")))?;
        if !meta.is_dir() {
            return Err(PortError::Validation("path is not a directory".to_owned()));
        }

        let mut created_files = Vec::new();
        let mut skipped_files = Vec::new();

        let project_json =
            ProjectFileSchema { project_id: request.project_id().to_owned(), version: 3 };
        let project_bytes = serde_json::to_vec_pretty(&project_json)
            .map_err(|e| PortError::Io(format!("serialize project.json: {e}")))?;

        let board_bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "project_id": request.project_id(),
            "cards": [],
        }))
        .map_err(|e| PortError::Io(format!("serialize board.json: {e}")))?;

        let orch_root = root.join(ORCH_DIR);
        Self::write_if_missing(
            &orch_root.join(PROJECT_FILE),
            &project_bytes,
            &mut created_files,
            &mut skipped_files,
        )
        .await?;
        Self::write_if_missing(
            &orch_root.join(BOARD_FILE),
            &board_bytes,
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
            let root_buf = root.to_path_buf();
            let output = Command::new("git")
                .arg("init")
                .current_dir(&root_buf)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .await
                .map_err(|e| PortError::Git(format!("git init: {e}")))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(PortError::Git(format!("git init failed: {stderr}")));
            }
            git_initialized = true;
        }

        Ok(ProjectInitBootstrap { created_files, skipped_files, git_initialized })
    }
}
