//! Resolves the shell working directory for card-scoped commands.

use std::path::Path;

use orch_domain::{CardId, ProjectId};

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeMetadataRepository;

/// Absolute directory for verification gates and stage hooks on a card.
pub async fn resolve_card_command_working_directory(
    projects: &dyn ProjectRepository,
    worktrees: &dyn WorktreeMetadataRepository,
    project_id: &ProjectId,
    card_id: &CardId,
) -> Result<String, PortError> {
    let project = projects
        .find_by_id(project_id)
        .await?
        .ok_or_else(|| PortError::Validation("project not found".into()))?;
    let root = project.path().as_str();
    let Some(record) = worktrees.find_by_card(project_id, card_id).await? else {
        return Ok(root.to_owned());
    };
    let joined = Path::new(root).join(record.path());
    Ok(joined.to_string_lossy().into_owned())
}
