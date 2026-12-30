//! [`ContinueCardTasksHandler`].

use domain::{
    AgentRunStatus, CardId, CardStage, ProjectId, TaskPromptDocuments, compose_task_prompts,
};

use super::start_card_run::{StartCardRunHandler, StartCardRunQuery};
use crate::shared::ports::PortError;

/// Goes on with the tasks of a card when an agent finished the ones before them.
pub struct ContinueCardTasksHandler<'a> {
    /// Starts the next one.
    pub start: StartCardRunHandler<'a>,
}

impl ContinueCardTasksHandler<'_> {
    /// Whether another run began. It stops at the first one that did not finish its tasks: what
    /// comes after may depend on them, and a person should look.
    pub async fn advance(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<bool, PortError> {
        let Some(line) = self.start.line.take(project_id, card_id) else { return Ok(false) };
        let run = self.start.runs.get(project_id, &line.run).await?;
        let status = run.map(|own| own.status());
        if matches!(status, None | Some(AgentRunStatus::Idle | AgentRunStatus::Running)) {
            // The one that ended was another, and a person began this one meanwhile.
            self.start.line.put(project_id, card_id, line);
            return Ok(false);
        }
        if status != Some(AgentRunStatus::Completed) {
            return Ok(false);
        }
        let board = self.start.boards.load(project_id).await?;
        let Some(card) = board.card(card_id).filter(|own| own.stage() == CardStage::Implement)
        else {
            return Ok(false);
        };
        let tasks = self.start.prompts.artifacts.read(project_id, card, "tasks.md").await?;
        let documents = TaskPromptDocuments { tasks: &tasks, ..TaskPromptDocuments::default() };
        let tasks = compose_task_prompts(documents).map_err(PortError::rejected)?;
        let is_done = |id: &String| tasks.iter().any(|own| own.id == *id && own.checked);
        if !line.tasks.iter().all(is_done) || tasks.iter().all(|own| own.checked) {
            return Ok(false);
        }
        let query = StartCardRunQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
            stage: Some(CardStage::Implement.as_str().to_owned()),
            check: None,
            each_task: true,
            profile_slug: line.profile_slug,
            provider_slug: line.provider_slug,
            prompt: None,
            model_id: None,
            reasoning_effort: None,
            permission_ceiling: None,
            extra_roots: Vec::new(),
        };
        self.start.handle(query).await?;
        Ok(true)
    }
}
