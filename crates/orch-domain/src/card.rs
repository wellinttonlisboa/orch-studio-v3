//! Card entity within a project board.

use crate::{CardId, DomainError, ProjectId};

/// Kanban-style status for an orchestration card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStatus {
    /// Not started.
    Backlog,
    /// Actively running.
    InProgress,
    /// Awaiting human or agent input.
    Blocked,
    /// Finished successfully.
    Done,
}

impl CardStatus {
    /// Stable API representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Done => "done",
        }
    }
}

/// Work item card bound to a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    id: CardId,
    project_id: ProjectId,
    title: String,
    status: CardStatus,
}

impl Card {
    /// Creates a card in the backlog.
    pub fn new(
        id: CardId,
        project_id: ProjectId,
        title: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyValue { field: "card title" });
        }
        Ok(Self { id, project_id, title, status: CardStatus::Backlog })
    }

    /// Card identifier.
    #[must_use]
    pub fn id(&self) -> &CardId {
        &self.id
    }

    /// Owning project.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Current title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Current status.
    #[must_use]
    pub fn status(&self) -> CardStatus {
        self.status
    }

    /// Moves the card to a new status if the transition is allowed.
    pub fn transition_to(&mut self, next: CardStatus) -> Result<(), DomainError> {
        if self.status == CardStatus::Done {
            return Err(DomainError::InvalidCardStatusTransition {
                from: self.status.as_str().to_owned(),
                to: next.as_str().to_owned(),
            });
        }
        if self.status == CardStatus::Backlog
            && matches!(next, CardStatus::Blocked | CardStatus::Done)
        {
            return Err(DomainError::InvalidCardStatusTransition {
                from: self.status.as_str().to_owned(),
                to: next.as_str().to_owned(),
            });
        }
        self.status = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Card, CardStatus};
    use crate::{CardId, ProjectId};

    #[test]
    fn card_starts_in_backlog() {
        let project = ProjectId::new("p1").expect("project");
        let card = Card::new(CardId::new("c1").expect("id"), project, "Task").expect("card");
        assert_eq!(card.status(), CardStatus::Backlog);
    }

    #[test]
    fn done_cards_are_immutable() {
        let project = ProjectId::new("p1").expect("project");
        let mut card = Card::new(CardId::new("c1").expect("id"), project, "Task").expect("card");
        card.transition_to(CardStatus::InProgress).expect("start");
        card.transition_to(CardStatus::Done).expect("finish");
        assert!(card.transition_to(CardStatus::InProgress).is_err());
    }
}
