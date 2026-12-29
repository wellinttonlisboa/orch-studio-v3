//! List global skills use case.

use crate::shared::ports::PortError;
use crate::skills::ports::GlobalSkillRepository;
use domain::{PluginsOff, SkillCatalog};

/// Lists global skills from the user home store.
pub struct ListGlobalSkillsQuery;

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
    pub async fn handle(&self, _query: ListGlobalSkillsQuery) -> Result<SkillCatalog, PortError> {
        let mut catalog = self.repo.list(&PluginsOff::default()).await?;
        catalog.skills.sort_by(|a, b| a.slug().as_str().cmp(b.slug().as_str()));
        Ok(catalog)
    }
}
