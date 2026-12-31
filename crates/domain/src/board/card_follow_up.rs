//! [`CardFollowUp`].

use super::card_id::CardId;
use super::error::BoardError;

/// A message that a person wrote for the agent of a card while it worked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFollowUp {
    id: String,
    card_id: CardId,
    content: String,
    provider_slug: String,
    model_id: Option<String>,
    reasoning_effort: Option<String>,
}

impl CardFollowUp {
    /// Constructs a follow-up with something in it.
    pub fn new(
        id: String,
        card_id: CardId,
        content: &str,
        provider_slug: String,
        model_id: Option<String>,
        reasoning_effort: Option<String>,
    ) -> Result<Self, BoardError> {
        let content = Self::content_of(content)?;
        if id.trim().is_empty() {
            return Err(BoardError::InvalidFollowUpId(id));
        }
        Ok(Self { id, card_id, content, provider_slug, model_id, reasoning_effort })
    }

    /// The text of a follow-up as it is kept.
    pub fn content_of(written: &str) -> Result<String, BoardError> {
        let content = written.trim();
        if content.is_empty() {
            return Err(BoardError::EmptyFollowUp);
        }
        Ok(content.to_owned())
    }

    /// Tells it from the others.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Card that it goes to.
    #[must_use]
    pub const fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// What it says.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// CLI that answers it.
    #[must_use]
    pub fn provider_slug(&self) -> &str {
        &self.provider_slug
    }

    /// Model for this follow-up, when the person picked one.
    #[must_use]
    pub fn model_id(&self) -> Option<&str> {
        self.model_id.as_deref()
    }

    /// Effort for this follow-up, when the person picked one.
    #[must_use]
    pub fn reasoning_effort(&self) -> Option<&str> {
        self.reasoning_effort.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_trimmed_words() {
        let card = CardId::new("c1").expect("id");
        let own = CardFollowUp::new(
            "f1".into(),
            card,
            "  Guard attempt < 1  ",
            "claude".into(),
            Some("opus".into()),
            Some("high".into()),
        )
        .expect("follow-up");
        assert_eq!(own.content(), "Guard attempt < 1");
        assert_eq!(own.model_id(), Some("opus"));
    }

    #[test]
    fn refuses_empty_words() {
        let card = CardId::new("c1").expect("id");
        assert_eq!(
            CardFollowUp::new("f1".into(), card, "   ", "claude".into(), None, None),
            Err(BoardError::EmptyFollowUp)
        );
    }
}
