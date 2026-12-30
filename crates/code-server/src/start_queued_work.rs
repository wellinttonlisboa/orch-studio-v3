//! Starts a request that was queued, or one that may start now.

use application::agent_session::use_cases::{
    CreateAgentSessionHandler, CreateAgentSessionQuery, SendAgentSessionMessageHandler,
    SendAgentSessionMessageQuery,
};
use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use application::board::use_cases::start_card_run::StartCardRunQuery;
use application::request_queue::use_cases::{QueuedChoice, attachments_of};
use application::shared::ports::PortError;
use application::worktree::use_cases::ensure_card_worktree_spec::{
    EnsureCardWorktreeSpecHandler, EnsureCardWorktreeSpecQuery,
};
use bootstrap::Runtime;
use domain::{AgentRunOwner, ProjectId, RequestWorkType};

/// What started.
pub struct StartedWork {
    /// Card that was created, when the work is a card.
    pub card: Option<String>,
    /// Conversation that was created, when the work is a chat or a quick task.
    pub session: Option<String>,
    /// Run that began.
    pub run: Option<String>,
}

/// A request that is about to start.
pub struct StartQueuedWork {
    /// Project it is for.
    pub project_id: String,
    /// What the agent should do.
    pub work_type: RequestWorkType,
    /// CLI that should do it.
    pub provider_slug: String,
    /// Words of the person.
    pub prompt: String,
    /// Model, effort, permission and attachments.
    pub choice: QueuedChoice,
}

fn title_of(prompt: &str) -> String {
    prompt.lines().next().unwrap_or(prompt).trim().chars().take(80).collect()
}

/// Starts the work of a request.
pub async fn start_queued_work(
    runtime: &Runtime,
    work: StartQueuedWork,
) -> Result<StartedWork, PortError> {
    match work.work_type {
        RequestWorkType::Card => start_card(runtime, work).await,
        RequestWorkType::Chat => start_session(runtime, work, true).await,
        RequestWorkType::QuickTask => start_session(runtime, work, false).await,
        RequestWorkType::Initiative => {
            Err(PortError::invalid("initiative.needs_workspace", work.project_id))
        }
    }
}

async fn start_card(runtime: &Runtime, work: StartQueuedWork) -> Result<StartedWork, PortError> {
    let created = CreateCardHandler::new(runtime.projects(), runtime.boards(), runtime.clock())
        .handle(CreateCardQuery {
            project_id: work.project_id.clone(),
            title: title_of(&work.prompt),
            description: Some(work.prompt.clone()),
            card_size: None,
            sprint_id: None,
            owner_handle: None,
            label_ids: Vec::new(),
        })
        .await?;
    let card_id = created.card.id().as_str().to_owned();
    let started = start_card_run(runtime, &work, &card_id).await;
    if started.is_err() {
        let _ = DeleteCardHandler::new(runtime.boards(), runtime.card_issues())
            .handle(DeleteCardQuery {
                project_id: work.project_id.clone(),
                card_id: card_id.clone(),
            })
            .await;
    }
    started
}

async fn start_card_run(
    runtime: &Runtime,
    work: &StartQueuedWork,
    card_id: &str,
) -> Result<StartedWork, PortError> {
    EnsureCardWorktreeSpecHandler::new(
        runtime.projects(),
        runtime.boards(),
        runtime.project_config_reader(),
        runtime.worktree_specs(),
        runtime.git_workspace_inspector(),
    )
    .handle(EnsureCardWorktreeSpecQuery {
        project_id: work.project_id.clone(),
        card_id: card_id.to_owned(),
        base_branch_override: None,
        override_reason: None,
    })
    .await?;
    let started = runtime
        .start_card_run()
        .handle(StartCardRunQuery {
            project_id: work.project_id.clone(),
            card_id: card_id.to_owned(),
            stage: None,
            check: None,
            each_task: false,
            profile_slug: None,
            provider_slug: Some(work.provider_slug.clone()),
            prompt: Some(work.prompt.clone()),
            model_id: work.choice.model_id.clone(),
            reasoning_effort: work.choice.reasoning_effort.clone(),
            permission_ceiling: Some(work.choice.permission_ceiling.clone()),
            extra_roots: Vec::new(),
        })
        .await?;
    Ok(StartedWork {
        card: Some(card_id.to_owned()),
        session: None,
        run: Some(started.snapshot.id().as_str().to_owned()),
    })
}

async fn start_session(
    runtime: &Runtime,
    work: StartQueuedWork,
    separate_copy: bool,
) -> Result<StartedWork, PortError> {
    let created = CreateAgentSessionHandler::new(
        runtime.projects(),
        runtime.agent_sessions(),
        runtime.session_copies(),
        runtime.clock(),
    )
    .handle(CreateAgentSessionQuery {
        project_id: work.project_id.clone(),
        title: title_of(&work.prompt),
        provider_slug: work.provider_slug.clone(),
        permission_ceiling: Some(work.choice.permission_ceiling.clone()),
        model_id: work.choice.model_id.clone(),
        reasoning_effort: work.choice.reasoning_effort.clone(),
        separate_copy,
    })
    .await?;
    let session_id = created.session.id().as_str().to_owned();
    SendAgentSessionMessageHandler::new(runtime.conversation_turns())
        .handle(SendAgentSessionMessageQuery {
            project_id: work.project_id.clone(),
            session_id: session_id.clone(),
            content: work.prompt,
            attachments: attachments_of(&work.choice.attachments)?,
            provider_slug: Some(work.provider_slug),
            permission_ceiling: Some(work.choice.permission_ceiling),
            model_id: work.choice.model_id,
            reasoning_effort: work.choice.reasoning_effort,
        })
        .await?;
    let project_id = ProjectId::new(work.project_id).map_err(PortError::rejected)?;
    let owner = AgentRunOwner::Conversation(
        domain::AgentSessionId::new(session_id.clone()).map_err(PortError::rejected)?,
    );
    let run_id = runtime
        .agent_run_registry()
        .active(&project_id, &owner)
        .await?
        .map(|own| own.id().as_str().to_owned());
    Ok(StartedWork { card: None, session: Some(session_id), run: run_id })
}
