//! Parses path lists for card git actions.

use domain::CardGitPath;

use crate::shared::ports::PortError;

/// Turns raw paths into validated worktree-relative paths.
pub fn parse_card_git_paths(paths: Vec<String>) -> Result<Vec<CardGitPath>, PortError> {
    paths.into_iter().map(|path| CardGitPath::new(path).map_err(PortError::rejected)).collect()
}

/// Path strings of validated paths.
#[must_use]
pub fn card_git_path_strings(paths: &[CardGitPath]) -> Vec<String> {
    paths.iter().map(|path| path.as_str().to_owned()).collect()
}
