//! Deterministic per-card worktree paths under `.orch-v3/worktrees/`.

use std::path::{Path, PathBuf};

use orch_application::shared::ports::PortError;
use orch_domain::CardId;

use crate::shared::safe_project_path::resolve_safe_relative_path;

/// Relative worktree directory for a card (under the project root).
#[must_use]
pub fn card_worktree_relative_path(card_id: &CardId) -> String {
    format!(".orch-v3/worktrees/{}", card_id.as_str())
}

/// Resolves a stored relative worktree path to an absolute directory inside the project.
pub fn resolve_worktree_directory(
    project_root: &Path,
    relative_path: &str,
) -> Result<PathBuf, PortError> {
    resolve_safe_relative_path(project_root, relative_path)
}
