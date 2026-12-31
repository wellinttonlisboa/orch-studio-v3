//! [`CardReviewNote`].

use super::card_id::CardId;
use super::error::BoardError;

/// An inline review note anchored to a line of a card worktree file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardReviewNote {
    id: String,
    card_id: CardId,
    path: String,
    line: u32,
    content: String,
    resolved: bool,
}

impl CardReviewNote {
    /// Constructs a note with a path, a line, and something to say.
    pub fn new(
        id: String,
        card_id: CardId,
        path: &str,
        line: u32,
        content: &str,
        resolved: bool,
    ) -> Result<Self, BoardError> {
        let content = Self::content_of(content)?;
        let path = path.trim();
        if id.trim().is_empty() {
            return Err(BoardError::InvalidFollowUpId(id));
        }
        if path.is_empty() || line == 0 {
            return Err(BoardError::EmptyFollowUp);
        }
        Ok(Self { id, card_id, path: path.to_owned(), line, content, resolved })
    }

    /// The text of a note as it is kept.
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

    /// Card that it belongs to.
    #[must_use]
    pub const fn card_id(&self) -> &CardId {
        &self.card_id
    }

    /// File in the worktree.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Line the note is anchored to.
    #[must_use]
    pub const fn line(&self) -> u32 {
        self.line
    }

    /// What it says.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Whether a person marked it resolved.
    #[must_use]
    pub const fn resolved(&self) -> bool {
        self.resolved
    }

    /// Follow-up text that carries the file and line into the Chat IDE queue.
    #[must_use]
    pub fn follow_up_text(&self) -> String {
        format!("{}:{} — {}", self.path, self.line, self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_path_line_and_words() {
        let card = CardId::new("c1").expect("id");
        let own = CardReviewNote::new(
            "n1".into(),
            card,
            "src/PixRetryPolicy.java",
            36,
            "  Guard attempt < 1  ",
            false,
        )
        .expect("note");
        assert_eq!(own.line(), 36);
        assert_eq!(own.follow_up_text(), "src/PixRetryPolicy.java:36 — Guard attempt < 1");
    }
}
