//! [`Adr`] entity.

use super::adr_id::AdrId;
use super::adr_status::AdrStatus;
use super::error::KnowledgeError;

/// Architecture decision record for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adr {
    id: AdrId,
    title: String,
    context: String,
    decision: String,
    consequences: String,
    status: AdrStatus,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl Adr {
    pub fn new(
        id: AdrId,
        title: impl Into<String>,
        context: impl Into<String>,
        decision: impl Into<String>,
        consequences: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(title));
        }
        Ok(Self {
            id,
            title,
            context: context.into(),
            decision: decision.into(),
            consequences: consequences.into(),
            status: AdrStatus::Proposed,
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: AdrId,
        title: String,
        context: String,
        decision: String,
        consequences: String,
        status: AdrStatus,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        if title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(title));
        }
        Ok(Self {
            id,
            title,
            context,
            decision,
            consequences,
            status,
            created_at_unix_ms,
            updated_at_unix_ms,
        })
    }

    #[must_use]
    pub fn id(&self) -> &AdrId {
        &self.id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn context(&self) -> &str {
        &self.context
    }

    #[must_use]
    pub fn decision(&self) -> &str {
        &self.decision
    }

    #[must_use]
    pub fn consequences(&self) -> &str {
        &self.consequences
    }

    #[must_use]
    pub const fn status(&self) -> AdrStatus {
        self.status
    }

    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    pub fn update_content(
        &mut self,
        title: impl Into<String>,
        context: impl Into<String>,
        decision: impl Into<String>,
        consequences: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<(), KnowledgeError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(title));
        }
        self.title = title;
        self.context = context.into();
        self.decision = decision.into();
        self.consequences = consequences.into();
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn set_status_from_token(
        &mut self,
        token: &str,
        now_unix_ms: i64,
    ) -> Result<(), KnowledgeError> {
        let next =
            AdrStatus::from_str_token(token).ok_or(KnowledgeError::InvalidAdrStatusTransition {
                from: self.status.as_str(),
                to: "?",
            })?;
        self.apply_status(next, now_unix_ms)
    }

    fn apply_status(&mut self, next: AdrStatus, now_unix_ms: i64) -> Result<(), KnowledgeError> {
        if next == self.status {
            return Ok(());
        }
        let updated = match (self.status, next) {
            (AdrStatus::Proposed, AdrStatus::Accepted) => self.status.accept()?,
            (AdrStatus::Accepted, AdrStatus::Deprecated) => self.status.deprecate()?,
            (AdrStatus::Accepted, AdrStatus::Superseded)
            | (AdrStatus::Deprecated, AdrStatus::Superseded) => self.status.supersede()?,
            (from, to) => {
                return Err(KnowledgeError::InvalidAdrStatusTransition {
                    from: from.as_str(),
                    to: to.as_str(),
                });
            }
        };
        self.status = updated;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }
}
