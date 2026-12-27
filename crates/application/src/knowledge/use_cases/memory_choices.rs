//! What a person chose about the memory: [`GetMemoryChoicesHandler`] and
//! [`SaveMemoryChoicesHandler`].

use domain::{MemoryChoices, ProjectId};

use crate::knowledge::ports::MemoryChoicesRepository;
use crate::shared::ports::PortError;

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetMemoryChoicesOutput {
    /// What was chosen there.
    pub own: MemoryChoices,
    /// Whether agents are reminded, with the general choices below.
    pub remembers: bool,
}

fn id_of(raw: Option<String>) -> Result<Option<ProjectId>, PortError> {
    raw.map(ProjectId::new).transpose().map_err(PortError::rejected)
}

/// Reads the choices of a project or, without one, the general ones.
pub struct GetMemoryChoicesHandler<'a> {
    choices: &'a dyn MemoryChoicesRepository,
}

impl<'a> GetMemoryChoicesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(choices: &'a dyn MemoryChoicesRepository) -> Self {
        Self { choices }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        project_id: Option<String>,
    ) -> Result<GetMemoryChoicesOutput, PortError> {
        let general = self.choices.load(None).await?;
        let own = match id_of(project_id)? {
            Some(id) => self.choices.load(Some(&id)).await?,
            None => general,
        };
        Ok(GetMemoryChoicesOutput { own, remembers: own.over(general).remembers() })
    }
}

/// Replaces the choices of a level.
pub struct SaveMemoryChoicesHandler<'a> {
    choices: &'a dyn MemoryChoicesRepository,
}

impl<'a> SaveMemoryChoicesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(choices: &'a dyn MemoryChoicesRepository) -> Self {
        Self { choices }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        project_id: Option<String>,
        choices: MemoryChoices,
    ) -> Result<(), PortError> {
        self.choices.save(id_of(project_id)?.as_ref(), choices).await
    }
}
