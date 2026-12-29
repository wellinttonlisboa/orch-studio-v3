//! [`ListCardTaskPromptsHandler`].

use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::shared::ports::PortError;
use domain::{CardId, ProjectId, TaskPrompt, TaskPromptDocuments, compose_task_prompts};

/// Which card.
#[derive(Debug, Clone)]
pub struct ListCardTaskPromptsQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// What the agent is told about a task, with what a person added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidedTaskPrompt {
    /// Taken from the documents.
    pub prompt: TaskPrompt,
    /// Written by a person.
    pub guidance: String,
}

/// Shows what the agent receives for each task before it touches the code.
pub struct ListCardTaskPromptsHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
}

impl<'a> ListCardTaskPromptsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
    ) -> Self {
        Self { boards, artifacts }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ListCardTaskPromptsQuery,
    ) -> Result<Vec<GuidedTaskPrompt>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let read = |name: &'static str| self.artifacts.read(&project_id, card, name);
        let (tasks, spec) = (read("tasks.md").await?, read("spec.md").await?);
        let (plan, quickstart) = (read("plan.md").await?, read("quickstart.md").await?);
        let documents = TaskPromptDocuments {
            tasks: &tasks,
            spec: &spec,
            plan: &plan,
            quickstart: &quickstart,
        };
        let mut all = Vec::new();
        for prompt in compose_task_prompts(documents).map_err(PortError::rejected)? {
            let guidance = self.artifacts.read(&project_id, card, &prompt.guidance_path()).await?;
            all.push(GuidedTaskPrompt { prompt, guidance });
        }
        Ok(all)
    }
}
