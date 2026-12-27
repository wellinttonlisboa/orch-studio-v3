//! [`ActionCopyPreparation`].

use std::sync::Arc;

use async_trait::async_trait;
use domain::{ProjectAction, ProjectId};

use crate::agent_run::ports::CopyPreparation;
use crate::project_action::ports::{NewCopies, ProjectActionRepository};
use crate::shared::ports::PortError;

/// Prepares a new copy with the actions of its project that are for that.
pub struct ActionCopyPreparation {
    actions: Arc<dyn ProjectActionRepository>,
    copies: Arc<dyn NewCopies>,
}

impl ActionCopyPreparation {
    /// Uses the actions of the projects.
    #[must_use]
    pub const fn new(
        actions: Arc<dyn ProjectActionRepository>,
        copies: Arc<dyn NewCopies>,
    ) -> Self {
        Self { actions, copies }
    }
}

#[async_trait]
impl CopyPreparation for ActionCopyPreparation {
    async fn commands(
        &self,
        project_id: &ProjectId,
        folder: &str,
    ) -> Result<Vec<String>, PortError> {
        if !self.copies.is_new(folder).await {
            return Ok(Vec::new());
        }
        let mut actions = self.actions.list(project_id).await?;
        actions.retain(ProjectAction::on_new_copy);
        // An agent in a copy without what it needs works badly, so it cannot be passed over.
        if let Some(waiting) = actions.iter().find(|own| !own.trusted()) {
            let subject = waiting.name().to_owned();
            return Err(PortError::Refused { code: "action.not_trusted", subject });
        }
        Ok(actions.iter().map(|own| own.command().to_owned()).collect())
    }

    async fn done(&self, folder: &str) {
        self.copies.prepared(folder).await;
    }
}
