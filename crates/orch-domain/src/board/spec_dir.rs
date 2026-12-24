//! Canonical relative spec directory for a card.

use super::card_id::CardId;

/// Relative path `.orch-v3/specs/<card_id>` for card spec artifacts.
#[must_use]
pub fn canonical_spec_dir(card_id: &CardId) -> String {
    format!(".orch-v3/specs/{}", card_id.as_str())
}
