//! How conversations begin: [`GetConversationDefaultsHandler`] and
//! [`SaveConversationDefaultsHandler`].

use domain::{AgentKindSlug, ConversationDefaults, PermissionCeiling, ProjectId, SeparateCopy};

use crate::settings::ports::ConversationDefaultsRepository;
use crate::shared::ports::PortError;

/// Which choices.
#[derive(Debug, Clone)]
pub struct GetConversationDefaultsQuery {
    /// None for the general ones.
    pub project_id: Option<String>,
}

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone)]
pub struct GetConversationDefaultsOutput {
    /// What was chosen there.
    pub own: ConversationDefaults,
    /// With the general choices below.
    pub in_effect: ConversationDefaults,
}

fn id_of(raw: Option<String>) -> Result<Option<ProjectId>, PortError> {
    raw.map(ProjectId::new).transpose().map_err(PortError::rejected)
}

/// Reads the choices of a level.
pub struct GetConversationDefaultsHandler<'a> {
    defaults: &'a dyn ConversationDefaultsRepository,
}

impl<'a> GetConversationDefaultsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(defaults: &'a dyn ConversationDefaultsRepository) -> Self {
        Self { defaults }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetConversationDefaultsQuery,
    ) -> Result<GetConversationDefaultsOutput, PortError> {
        let general = self.defaults.load(None).await?;
        let Some(project_id) = id_of(query.project_id)? else {
            return Ok(GetConversationDefaultsOutput { own: general.clone(), in_effect: general });
        };
        let own = self.defaults.load(Some(&project_id)).await?;
        let in_effect = own.over(&general);
        Ok(GetConversationDefaultsOutput { own, in_effect })
    }
}

/// Replaces the choices of a level. A missing one follows the next level again.
#[derive(Debug, Clone)]
pub struct SaveConversationDefaultsCommand {
    /// None for the general ones.
    pub project_id: Option<String>,
    /// Slug of the CLI.
    pub provider: Option<String>,
    /// Token of what it may do.
    pub permission: Option<String>,
    /// `ask`, `always`, or `never`.
    pub separate_copy: Option<String>,
}

/// Keeps the choices of a level.
pub struct SaveConversationDefaultsHandler<'a> {
    defaults: &'a dyn ConversationDefaultsRepository,
}

impl<'a> SaveConversationDefaultsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(defaults: &'a dyn ConversationDefaultsRepository) -> Self {
        Self { defaults }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveConversationDefaultsCommand) -> Result<(), PortError> {
        let invalid = |raw: &str| PortError::invalid("request.invalid_value", raw.to_owned());
        let project_id = id_of(command.project_id)?;
        let provider = command.provider.map(AgentKindSlug::new).transpose();
        let permission = command.permission.as_deref().map(PermissionCeiling::from_str_token);
        let copy =
            command.separate_copy.map(|raw| SeparateCopy::parse(&raw).ok_or_else(|| invalid(&raw)));
        let defaults = ConversationDefaults {
            provider: provider.map_err(PortError::rejected)?,
            permission: permission.transpose().map_err(PortError::rejected)?,
            separate_copy: copy.transpose()?,
        };
        self.defaults.save(project_id.as_ref(), &defaults).await
    }
}
