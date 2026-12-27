//! [`AskAgentAboutMergeRequestHandler`].

use domain::{
    AgentRunOwner, AgentRunSnapshot, CardStage, MergeRequest, MergeRequestState, ProjectId,
    ReviewThread,
};

use super::agent_request::{AgentRequest, JobLog, pipeline_prompt, threads_prompt};
use super::plan_merge_request::PlanMergeRequestHandler;
use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::BoardRepository;
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::merge_request::cards_by_branch::CardsByBranch;
use crate::merge_request::ports::{HostAccess, MergeRequestHost};
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Jobs whose logs the agent gets.
const MOST_LOGS: usize = 3;
const NOT_OPEN: &str = "merge_request.not_open";
const NO_CARD: &str = "merge_request.no_card";
const BRANCH_ELSEWHERE: &str = "merge_request.branch_elsewhere";
const NOTHING_TO_SOLVE: &str = "merge_request.nothing_to_solve";

/// Asks the agent of a card to solve something in its merge request.
#[derive(Debug, Clone)]
pub struct AskAgentAboutMergeRequestCommand {
    /// Project of the app.
    pub project_id: String,
    /// Number of the merge request.
    pub number: u64,
    /// What to solve.
    pub request: AgentRequest,
}

/// Starts the agent of the implementation in the folder that has the branch of the card, with what
/// the review said or what the pipeline wrote.
pub struct AskAgentAboutMergeRequestHandler<'a> {
    /// Server of the project.
    pub host: ProjectHost<'a>,
    /// Merge requests.
    pub merge_requests: &'a dyn MergeRequestHost,
    /// Finds the folder of the branch.
    pub plans: PlanMergeRequestHandler<'a>,
    /// Boards.
    pub boards: &'a dyn BoardRepository,
    /// Branches of the cards.
    pub specs: &'a dyn CardWorktreeSpecRepository,
    /// Runs agents.
    pub executor: &'a dyn AgentRunExecutor,
    /// Agents at work.
    pub runs: &'a dyn AgentRunRegistry,
    /// Agent of the stage.
    pub execution: ResolveStageExecutionHandler<'a>,
}

fn refused(code: &'static str, subject: &str) -> PortError {
    PortError::Refused { code, subject: subject.to_owned() }
}

impl AskAgentAboutMergeRequestHandler<'_> {
    /// Runs the use case.
    pub async fn handle(
        &self,
        command: AskAgentAboutMergeRequestCommand,
    ) -> Result<AgentRunSnapshot, PortError> {
        let project_id = ProjectId::new(command.project_id).map_err(PortError::rejected)?;
        let (access, repository) = self.host.access(&project_id).await?;
        let own = self.merge_requests.read(&access, command.number).await?;
        let called = format!("!{}", command.number);
        if own.summary.state != MergeRequestState::Open {
            return Err(refused(NOT_OPEN, &called));
        }
        let cards = CardsByBranch::read(self.boards, self.specs, &project_id).await?;
        let card = cards.of(&own.summary).ok_or_else(|| refused(NO_CARD, &called))?;
        let spec = self.specs.find_by_card(&project_id, card.id()).await?;
        let folder = match &spec {
            Some(spec) => self.plans.folder(&repository, spec).await,
            None => None,
        };
        let folder = folder.ok_or_else(|| refused(BRANCH_ELSEWHERE, &own.summary.source_branch))?;
        let prompt = match &command.request {
            AgentRequest::Threads(ids) => self.about_threads(&access, &own, ids).await?,
            AgentRequest::Pipeline => self.about_pipeline(&access, &own).await?,
        };
        let stage = CardStage::Implement;
        let execution = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                stage,
                profile_slug: None,
                provider_slug: None,
            })
            .await?;
        let mut edit = self.boards.edit(&project_id).await?;
        let kept = edit
            .board_mut()
            .card_mut(card.id())
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, card.id(), card.title()).await?;
        if kept.stage() == CardStage::Done {
            return Err(refused("card.already_delivered", card.title()));
        }
        kept.go_to(stage).map_err(PortError::rejected)?;
        start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id: self.executor.next_id()?,
                project_id,
                owner: AgentRunOwner::Card(card.id().clone()),
                stage: Some(stage),
                working_directory: folder,
                task: execution.into_task(prompt),
            },
        )
        .await
    }

    async fn about_threads(
        &self,
        access: &HostAccess,
        own: &MergeRequest,
        ids: &[String],
    ) -> Result<String, PortError> {
        let code = self.merge_requests.code(access, own.summary.number).await?;
        let asked = |thread: &&ReviewThread| {
            if ids.is_empty() { thread.waits() } else { ids.contains(&thread.id) }
        };
        let threads: Vec<_> = code.threads.iter().filter(asked).collect();
        if threads.is_empty() {
            return Err(refused(NOTHING_TO_SOLVE, ""));
        }
        Ok(threads_prompt(&own.summary, &threads))
    }

    async fn about_pipeline(
        &self,
        access: &HostAccess,
        own: &MergeRequest,
    ) -> Result<String, PortError> {
        let jobs = own.pipeline.iter().flat_map(|own| &own.failed_jobs).take(MOST_LOGS);
        let mut logs = Vec::new();
        for job in jobs {
            let text = self.merge_requests.job_log(access, job.id).await?;
            logs.push(JobLog { name: job.name.clone(), text });
        }
        if logs.is_empty() {
            return Err(refused(NOTHING_TO_SOLVE, ""));
        }
        Ok(pipeline_prompt(&own.summary, &logs))
    }
}
