//! [`ListAttentionFeedHandler`].

use std::collections::HashSet;

use domain::AttentionItem;

use super::list_project_attention_items::{
    ListProjectAttentionItemsHandler, ListProjectAttentionItemsQuery,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Input for building the attention feed.
#[derive(Debug, Clone, Copy, Default)]
pub struct ListAttentionFeedQuery;

/// What needs the person in every project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAttentionFeedOutput {
    /// Items sorted by creation time.
    pub items: Vec<AttentionItem>,
}

/// Puts together what needs the person in each project.
pub struct ListAttentionFeedHandler<'a> {
    projects: &'a dyn ProjectRepository,
    of_project: ListProjectAttentionItemsHandler<'a>,
}

impl<'a> ListAttentionFeedHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        of_project: ListProjectAttentionItemsHandler<'a>,
    ) -> Self {
        Self { projects, of_project }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        _query: ListAttentionFeedQuery,
    ) -> Result<ListAttentionFeedOutput, PortError> {
        let mut items = Vec::new();
        for project in self.projects.list().await? {
            if project.catalog().is_archived() {
                continue;
            }
            let project_id = project.id().as_str().to_owned();
            // A project whose folder is gone or broken does not silence the others.
            let of_project =
                self.of_project.handle(ListProjectAttentionItemsQuery { project_id }).await;
            items.extend(of_project.into_iter().flat_map(|own| own.items));
        }
        // What belongs to no project comes once with each of them.
        let mut seen = HashSet::new();
        items.retain(|item: &AttentionItem| seen.insert(item.id().as_str().to_owned()));
        items.sort_by_key(AttentionItem::created_at_unix_ms);
        Ok(ListAttentionFeedOutput { items })
    }
}
