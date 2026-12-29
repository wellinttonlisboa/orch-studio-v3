//! Starts a request that was queued, or one that may start now.

use application::agent_session::use_cases::{
    CreateAgentSessionHandler, CreateAgentSessionQuery, SendAgentSessionMessageHandler,
    SendAgentSessionMessageQuery,
};
use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use application::board::use_cases::start_card_run::StartCardRunQuery;
use application::shared::ports::PortError;
use application::worktree::use_cases::ensure_card_worktree_spec::{
    EnsureCardWorktreeSpecHandler, EnsureCardWorktreeSpecQuery,
};
use bootstrap::Runtime;
use domain::RequestWorkType;

/// What started.
pub struct StartedWork {
    /// Card that was created, when the work is a card.
    pub card_id: Option<String>,
    /// Conversation that was created, when the work is a chat or a quick task.
    pub session_id: Option<String>,
}

fn title_of(prompt: &str) -> String {
    prompt.lines().next().unwrap_or(prompt).trim().chars().take(80).collect()
}

/// Starts the work of a request.
pub async fn start_queued_work(
    runtime: &Runtime,
    project_id: String,
    work_type: RequestWorkType,
    provider_slug: String,
    prompt: String,
) -> Result<StartedWork, PortError> {
    match work_type {
        RequestWorkType::Card => start_card(runtime, project_id, provider_slug, prompt).await,
        RequestWorkType::Chat => {
            start_session(runtime, project_id, provider_slug, prompt, true).await
        }
        RequestWorkType::QuickTask => {
            start_session(runtime, project_id, provider_slug, prompt, false).await
        }
    }
}

async fn start_card(
    runtime: &Runtime,
    project_id: String,
    provider_slug: String,
    prompt: String,
) -> Result<StartedWork, PortError> {
    let created = CreateCardHandler::new(runtime.projects(), runtime.boards(), runtime.clock())
        .handle(CreateCardQuery {
            project_id: project_id.clone(),
            title: title_of(&prompt),
            description: Some(prompt.clone()),
            card_size: None,
            sprint_id: None,
            owner_handle: None,
            label_ids: Vec::new(),
        })
        .await?;
    let card_id = created.card.id().as_str().to_owned();
    EnsureCardWorktreeSpecHandler::new(
        runtime.projects(),
        runtime.boards(),
        runtime.project_config_reader(),
        runtime.worktree_specs(),
        runtime.git_workspace_inspector(),
    )
    .handle(EnsureCardWorktreeSpecQuery {
        project_id: project_id.clone(),
        card_id: card_id.clone(),
        base_branch_override: None,
        override_reason: None,
    })
    .await?;
    runtime
        .start_card_run()
        .handle(StartCardRunQuery {
            project_id,
            card_id: card_id.clone(),
            stage: None,
            check: None,
            each_task: false,
            profile_slug: None,
            provider_slug: Some(provider_slug),
            prompt: Some(prompt),
        })
        .await?;
    Ok(StartedWork { card_id: Some(card_id), session_id: None })
}

async fn start_session(
    runtime: &Runtime,
    project_id: String,
    provider_slug: String,
    prompt: String,
    separate_copy: bool,
) -> Result<StartedWork, PortError> {
    let created = CreateAgentSessionHandler::new(
        runtime.projects(),
        runtime.agent_sessions(),
        runtime.session_copies(),
        runtime.clock(),
    )
    .handle(CreateAgentSessionQuery {
        project_id: project_id.clone(),
        title: title_of(&prompt),
        provider_slug: provider_slug.clone(),
        permission_ceiling: None,
        separate_copy,
    })
    .await?;
    let session_id = created.session.id().as_str().to_owned();
    SendAgentSessionMessageHandler::new(runtime.conversation_turns())
        .handle(SendAgentSessionMessageQuery {
            project_id,
            session_id: session_id.clone(),
            content: prompt,
            attachments: Vec::new(),
            provider_slug: Some(provider_slug),
            permission_ceiling: None,
        })
        .await?;
    Ok(StartedWork { card_id: None, session_id: Some(session_id) })
}
