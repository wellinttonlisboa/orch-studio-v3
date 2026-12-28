//! Filesystem [`WorkspaceInspector`] adapter.

use std::path::Path;

use application::project::ports::WorkspaceInspector;
use application::shared::ports::PortError;
use domain::{DetectedStack, PROJECT_DIR, ProjectAnalysis};
use tokio::process::Command;

/// Stack markers scanned at the workspace root.
const STACK_MARKERS: &[(&str, &str, &str)] = &[
    ("typescript", "TypeScript", "tsconfig.json"),
    ("node", "Node.js", "package.json"),
    ("rust", "Rust", "Cargo.toml"),
    ("python", "Python", "pyproject.toml"),
    ("python", "Python", "requirements.txt"),
    ("go", "Go", "go.mod"),
    ("java", "Java", "pom.xml"),
    ("java", "Java", "build.gradle"),
    ("java", "Java", "build.gradle.kts"),
    ("swift", "Swift", "Package.swift"),
    ("ruby", "Ruby", "Gemfile"),
    ("php", "PHP", "composer.json"),
    ("dart", "Dart", "pubspec.yaml"),
    ("elixir", "Elixir", "mix.exs"),
    ("terraform", "Terraform", "main.tf"),
    ("dotnet", ".NET", "global.json"),
];

/// Tokio-backed workspace inspection.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsWorkspaceInspector;

impl FsWorkspaceInspector {
    async fn is_file(root: &Path, name: &str) -> bool {
        tokio::fs::metadata(root.join(name)).await.is_ok_and(|meta| meta.is_file())
    }

    async fn is_dir(root: &Path, name: &str) -> bool {
        tokio::fs::metadata(root.join(name)).await.is_ok_and(|meta| meta.is_dir())
    }

    async fn stacks_of(root: &Path) -> Vec<DetectedStack> {
        let mut stacks = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (id, label, marker) in STACK_MARKERS {
            if seen.contains(*id) {
                continue;
            }
            if Self::is_file(root, marker).await {
                stacks.push(DetectedStack::new(*id, *label, *marker));
                seen.insert(*id);
            }
        }
        stacks
    }

    async fn git_branch(root: &Path) -> Option<String> {
        if !Self::is_dir(root, ".git").await {
            return None;
        }
        let root = root.to_path_buf();
        let output = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(&root)
            .output()
            .await
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let branch = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if branch.is_empty() { None } else { Some(branch) }
    }
}

#[async_trait::async_trait]
impl WorkspaceInspector for FsWorkspaceInspector {
    async fn analyze(&self, root_path: &str) -> Result<ProjectAnalysis, PortError> {
        let root = Path::new(root_path);
        let directory_exists = tokio::fs::metadata(root).await.is_ok_and(|m| m.is_dir());
        let is_git_repo = Self::is_dir(root, ".git").await;
        let git_branch = if is_git_repo { Self::git_branch(root).await } else { None };
        let has_project_folder = Self::is_dir(root, PROJECT_DIR).await;
        let has_agents_md = Self::is_file(root, "AGENTS.md").await;
        let detected_stacks =
            if directory_exists { Self::stacks_of(root).await } else { Vec::new() };

        Ok(ProjectAnalysis::new(
            root_path.to_owned(),
            directory_exists,
            is_git_repo,
            git_branch,
            has_project_folder,
            has_agents_md,
            detected_stacks,
            0,
        ))
    }

    async fn detect_stacks(&self, root_path: &str) -> Result<Vec<DetectedStack>, PortError> {
        Ok(Self::stacks_of(Path::new(root_path)).await)
    }

    async fn is_writable(&self, root_path: &str) -> Result<bool, PortError> {
        let root = Path::new(root_path);
        if !tokio::fs::metadata(root).await.is_ok_and(|m| m.is_dir()) {
            return Ok(false);
        }
        let probe = root.join(format!(".code_studio_write_probe_{}", std::process::id()));
        let ok = tokio::fs::write(&probe, b"ok").await.is_ok();
        if ok {
            let _ = tokio::fs::remove_file(&probe).await;
        }
        Ok(ok)
    }
}
