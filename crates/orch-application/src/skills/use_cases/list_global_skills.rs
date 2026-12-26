//! List global skills use case.

use crate::shared::ports::PortError;
use crate::skills::ports::GlobalSkillRepository;
use orch_domain::Skill;

/// Lists global skills from the user home store.
pub struct ListGlobalSkillsQuery;

/// Global skill list result.
pub struct ListGlobalSkillsOutput {
    /// Skills sorted by slug.
    pub items: Vec<Skill>,
}

/// Lists skills from the global store.
pub struct ListGlobalSkillsHandler<'a> {
    repo: &'a dyn GlobalSkillRepository,
}

impl<'a> ListGlobalSkillsHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn GlobalSkillRepository) -> Self {
        Self { repo }
    }

    /// Returns global skills sorted by slug.
    pub async fn handle(
        &self,
        _query: ListGlobalSkillsQuery,
    ) -> Result<ListGlobalSkillsOutput, PortError> {
        let mut items = self.repo.list().await?;
        items.sort_by(|a, b| a.slug().as_str().cmp(b.slug().as_str()));
        Ok(ListGlobalSkillsOutput { items })
    }
}
