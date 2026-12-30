//! Stored form of one working agent inside an activity event.

use application::agent_run::use_cases::WorkingAgent;
use domain::{
    AgentRunId, AgentRunOwner, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, CardStage,
};
use serde::{Deserialize, Serialize};

/// JSON body of the agents at work.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredWorkingAgent {
    id: String,
    owner: String,
    stage: Option<String>,
    provider_slug: String,
    status: String,
    takes_answers: bool,
    waits_for_person: bool,
    started_at_unix_ms: u64,
    finished_at_unix_ms: Option<u64>,
    project_id: String,
    project_name: String,
    title: String,
    in_project_folder: bool,
    doing: Option<String>,
}

impl StoredWorkingAgent {
    pub(super) fn from_working(agent: &WorkingAgent) -> Self {
        let run = &agent.run;
        Self {
            id: run.id().as_str().to_owned(),
            owner: run.owner().key(),
            stage: run.stage().map(|stage| stage.as_str().to_owned()),
            provider_slug: run.provider_slug().to_owned(),
            status: run.status().as_str().to_owned(),
            takes_answers: run.takes_answers(),
            waits_for_person: run.waits_for_person(),
            started_at_unix_ms: run.started_at_unix_ms(),
            finished_at_unix_ms: run.finished_at_unix_ms(),
            project_id: agent.project_id.clone(),
            project_name: agent.project_name.clone(),
            title: agent.title.clone(),
            in_project_folder: agent.in_project_folder,
            doing: agent.doing.clone(),
        }
    }

    pub(super) fn into_working(self) -> Option<WorkingAgent> {
        let id = AgentRunId::new(self.id).ok()?;
        let owner = AgentRunOwner::from_key(&self.owner)?;
        let status = AgentRunStatus::from_str_token(&self.status)?;
        let mut run = AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id,
            owner,
            stage: self.stage.as_deref().and_then(CardStage::from_str_token),
            provider_slug: self.provider_slug,
            status,
            takes_answers: self.takes_answers,
            started_at_unix_ms: self.started_at_unix_ms,
            finished_at_unix_ms: self.finished_at_unix_ms,
        });
        run.wait_for_person(self.waits_for_person);
        Some(WorkingAgent {
            run,
            project_id: self.project_id,
            project_name: self.project_name,
            title: self.title,
            in_project_folder: self.in_project_folder,
            doing: self.doing,
        })
    }
}
