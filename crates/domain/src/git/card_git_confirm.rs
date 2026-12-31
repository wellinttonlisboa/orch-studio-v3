//! Destructive confirm flags for card git actions.

use super::error::GitError;

/// Discard needs an explicit confirm.
pub fn require_discard_confirm(confirm: bool) -> Result<(), GitError> {
    if confirm { Ok(()) } else { Err(GitError::DiscardNeedsConfirm) }
}

/// Force-push needs an explicit destructive confirm.
pub fn require_force_push_confirm(force: bool, confirm: bool) -> Result<(), GitError> {
    if force && !confirm { Err(GitError::ForcePushNeedsConfirm) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::{require_discard_confirm, require_force_push_confirm};
    use crate::git::GitError;

    #[test]
    fn discard_without_confirm_is_refused() {
        assert_eq!(require_discard_confirm(false).unwrap_err(), GitError::DiscardNeedsConfirm);
        assert!(require_discard_confirm(true).is_ok());
    }

    #[test]
    fn force_push_without_confirm_is_refused() {
        assert_eq!(
            require_force_push_confirm(true, false).unwrap_err(),
            GitError::ForcePushNeedsConfirm
        );
        assert!(require_force_push_confirm(true, true).is_ok());
        assert!(require_force_push_confirm(false, false).is_ok());
    }
}
