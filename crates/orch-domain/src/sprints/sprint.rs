//! [`Sprint`] aggregate.

use crate::project::ProjectId;

use super::error::SprintError;
use super::sprint_card_link::SprintCardLink;
use super::sprint_id::SprintId;
use super::sprint_scope::SprintScope;
use super::sprint_status::SprintStatus;

/// Time-boxed delivery container with optional board links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprint {
    id: SprintId,
    scope: SprintScope,
    name: String,
    goal: String,
    start_date_unix_ms: i64,
    end_date_unix_ms: Option<i64>,
    status: SprintStatus,
    linked_card_links: Vec<SprintCardLink>,
    linked_project_ids: Vec<ProjectId>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl Sprint {
    /// Creates a planned sprint.
    pub fn new(
        id: SprintId,
        scope: SprintScope,
        name: impl Into<String>,
        goal: impl Into<String>,
        start_date_unix_ms: i64,
        end_date_unix_ms: Option<i64>,
        now_unix_ms: i64,
    ) -> Result<Self, SprintError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(SprintError::InvalidSprintName(name));
        }
        if let Some(end) = end_date_unix_ms {
            if end < start_date_unix_ms {
                return Err(SprintError::InvalidDateRange);
            }
        }
        Ok(Self {
            id,
            scope,
            name,
            goal: goal.into(),
            start_date_unix_ms,
            end_date_unix_ms,
            status: SprintStatus::Planned,
            linked_card_links: Vec::new(),
            linked_project_ids: Vec::new(),
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        })
    }

    /// Rehydrates from persistence.
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: SprintId,
        scope: SprintScope,
        name: String,
        goal: String,
        start_date_unix_ms: i64,
        end_date_unix_ms: Option<i64>,
        status: SprintStatus,
        linked_card_links: Vec<SprintCardLink>,
        linked_project_ids: Vec<ProjectId>,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Result<Self, SprintError> {
        if name.trim().is_empty() {
            return Err(SprintError::InvalidSprintName(name));
        }
        if let Some(end) = end_date_unix_ms {
            if end < start_date_unix_ms {
                return Err(SprintError::InvalidDateRange);
            }
        }
        Ok(Self {
            id,
            scope,
            name,
            goal,
            start_date_unix_ms,
            end_date_unix_ms,
            status,
            linked_card_links,
            linked_project_ids,
            created_at_unix_ms,
            updated_at_unix_ms,
        })
    }

    #[must_use]
    pub fn id(&self) -> &SprintId {
        &self.id
    }

    #[must_use]
    pub fn scope(&self) -> &SprintScope {
        &self.scope
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn goal(&self) -> &str {
        &self.goal
    }

    #[must_use]
    pub const fn start_date_unix_ms(&self) -> i64 {
        self.start_date_unix_ms
    }

    #[must_use]
    pub const fn end_date_unix_ms(&self) -> Option<i64> {
        self.end_date_unix_ms
    }

    #[must_use]
    pub const fn status(&self) -> SprintStatus {
        self.status
    }

    #[must_use]
    pub fn linked_card_links(&self) -> &[SprintCardLink] {
        &self.linked_card_links
    }

    #[must_use]
    pub fn linked_project_ids(&self) -> &[ProjectId] {
        &self.linked_project_ids
    }

    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    /// Updates editable fields.
    pub fn update_details(
        &mut self,
        name: impl Into<String>,
        goal: impl Into<String>,
        start_date_unix_ms: i64,
        end_date_unix_ms: Option<i64>,
        now_unix_ms: i64,
    ) -> Result<(), SprintError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(SprintError::InvalidSprintName(name));
        }
        if let Some(end) = end_date_unix_ms {
            if end < start_date_unix_ms {
                return Err(SprintError::InvalidDateRange);
            }
        }
        self.name = name;
        self.goal = goal.into();
        self.start_date_unix_ms = start_date_unix_ms;
        self.end_date_unix_ms = end_date_unix_ms;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    /// Sets status from API token.
    pub fn set_status_from_token(
        &mut self,
        token: &str,
        now_unix_ms: i64,
    ) -> Result<(), SprintError> {
        let next = SprintStatus::from_str_token(token).ok_or(
            SprintError::InvalidSprintStatusTransition { from: self.status.as_str(), to: "?" },
        )?;
        self.apply_status(next, now_unix_ms)
    }

    fn apply_status(&mut self, next: SprintStatus, now_unix_ms: i64) -> Result<(), SprintError> {
        if next == self.status {
            return Ok(());
        }
        let updated = match (self.status, next) {
            (SprintStatus::Planned, SprintStatus::Active) => self.status.activate()?,
            (SprintStatus::Active, SprintStatus::Completed) => self.status.complete()?,
            (_, SprintStatus::Archived) => self.status.archive()?,
            (from, to) => {
                return Err(SprintError::InvalidSprintStatusTransition {
                    from: from.as_str(),
                    to: to.as_str(),
                });
            }
        };
        self.status = updated;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn link_card(&mut self, link: SprintCardLink, now_unix_ms: i64) -> Result<(), SprintError> {
        if self.linked_card_links.iter().any(|existing| existing == &link) {
            return Err(SprintError::DuplicateCardLink);
        }
        self.linked_card_links.push(link);
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn unlink_card(
        &mut self,
        project_id: &ProjectId,
        card_id: &crate::CardId,
        now_unix_ms: i64,
    ) -> Result<(), SprintError> {
        let pos = self
            .linked_card_links
            .iter()
            .position(|link| link.project_id() == project_id && link.card_id() == card_id)
            .ok_or(SprintError::CardLinkNotFound)?;
        self.linked_card_links.remove(pos);
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn link_project(
        &mut self,
        project_id: ProjectId,
        now_unix_ms: i64,
    ) -> Result<(), SprintError> {
        if self.linked_project_ids.iter().any(|id| id == &project_id) {
            return Err(SprintError::DuplicateProjectLink);
        }
        self.linked_project_ids.push(project_id);
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardId;

    fn sample_sprint() -> Sprint {
        Sprint::new(
            SprintId::new("sp-1").expect("id"),
            SprintScope::Global,
            "Wave 3",
            "Ship sprints",
            1_000,
            None,
            1_000,
        )
        .expect("sprint")
    }

    #[test]
    fn link_and_unlink_card() {
        let mut sprint = sample_sprint();
        let pid = ProjectId::new("demo").expect("pid");
        let cid = CardId::new("card-1").expect("cid");
        let link = SprintCardLink::new(pid.clone(), cid.clone());
        sprint.link_card(link, 2_000).expect("link");
        assert_eq!(sprint.linked_card_links().len(), 1);
        sprint.unlink_card(&pid, &cid, 3_000).expect("unlink");
        assert!(sprint.linked_card_links().is_empty());
    }
}
