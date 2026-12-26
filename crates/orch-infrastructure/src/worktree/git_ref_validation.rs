//! Validates git ref names before subprocess use.

use orch_application::shared::ports::PortError;
use orch_domain::GitBranchName;

/// Validates a remote name (`origin`, …).
pub fn validate_remote_name(remote: &str) -> Result<(), PortError> {
    if remote.trim().is_empty() || remote.starts_with('-') {
        return Err(PortError::Validation("invalid remote name".into()));
    }
    Ok(())
}

/// Validates a branch ref.
pub fn validate_branch(branch: &str) -> Result<(), PortError> {
    GitBranchName::new(branch).map_err(|e| PortError::Validation(e.to_string()))?;
    Ok(())
}

/// Validates a start-point that may be `remote/branch`, branch, or sha.
pub fn validate_start_point(start_point: &str) -> Result<(), PortError> {
    let trimmed = start_point.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return Err(PortError::Validation("invalid git start point".into()));
    }
    if trimmed.len() == 40 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(());
    }
    if let Some((_remote, branch)) = trimmed.split_once('/') {
        validate_branch(branch)?;
        return Ok(());
    }
    validate_branch(trimmed)
}
