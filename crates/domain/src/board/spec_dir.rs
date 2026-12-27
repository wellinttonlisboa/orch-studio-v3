//! Canonical relative spec directory for a card.

use super::card_id::CardId;
use crate::project::PROJECT_DIR;

/// Relative path `.code/specs/<card_id>` for card spec artifacts.
#[must_use]
pub fn canonical_spec_dir(card_id: &CardId) -> String {
    format!("{PROJECT_DIR}/specs/{}", card_id.as_str())
}
