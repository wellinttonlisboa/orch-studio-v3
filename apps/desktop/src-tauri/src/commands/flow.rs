#![allow(missing_docs)]

use orch_application::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use orch_application::flow::use_cases::list_agent_questions::{
    ListAgentQuestionsHandler, ListAgentQuestionsQuery,
};
use orch_application::flow::use_cases::list_approvals::{ListApprovalsHandler, ListApprovalsQuery};
use orch_application::flow::use_cases::request_approval::{
    RequestApprovalHandler, RequestApprovalQuery,
};
use orch_application::worktree::use_cases::create_card_worktree::{
    CreateCardWorktreeHandler, CreateCardWorktreeQuery,
};
use orch_application::worktree::use_cases::list_worktrees::{
    ListWorktreesHandler, ListWorktreesQuery,
};
use orch_application::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use orch_contracts::flow::{AgentQuestionDto, ApprovalDto, GateEvaluationDto, RequestApprovalBody};
use orch_contracts::worktree::CardWorktreeDto;

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn evaluate_card_gates(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    gate: Option<String>,
) -> Result<GateEvaluationDto, CommandError> {
    let handler = state.0.evaluate_card_gates_handler();
    let out = handler
        .handle(EvaluateCardGatesQuery {
            project_id,
            card_id,
            gate: gate.unwrap_or_else(|| "complete_card".into()),
        })
        .await
        .map_err(CommandError::port)?;
    Ok(GateEvaluationDto::from(out.evaluation))
}

#[tauri::command]
pub async fn list_approvals(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: Option<String>,
) -> Result<Vec<ApprovalDto>, CommandError> {
    let handler = ListApprovalsHandler::new(state.0.approvals());
    let out = handler
        .handle(ListApprovalsQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(out.approvals.into_iter().map(ApprovalDto::from).collect())
}

#[tauri::command]
pub async fn request_approval(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    body: RequestApprovalBody,
) -> Result<ApprovalDto, CommandError> {
    let handler = RequestApprovalHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.approvals(),
        state.0.clock(),
    );
    let out = handler
        .handle(RequestApprovalQuery {
            project_id,
            card_id: body.card_id,
            scope_token: body.scope_token,
            scope_label: body.scope_label,
            required: body.required,
            requested_by: body.requested_by,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(ApprovalDto::from(out.approval))
}

#[tauri::command]
pub async fn list_agent_questions(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: Option<String>,
) -> Result<Vec<AgentQuestionDto>, CommandError> {
    let handler = ListAgentQuestionsHandler::new(state.0.agent_questions());
    let out = handler
        .handle(ListAgentQuestionsQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(out.questions.into_iter().map(AgentQuestionDto::from).collect())
}

#[tauri::command]
pub async fn list_worktrees(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
) -> Result<Vec<CardWorktreeDto>, CommandError> {
    let handler =
        ListWorktreesHandler::new(state.0.projects(), state.0.worktrees(), state.0.worktree_git());
    let out =
        handler.handle(ListWorktreesQuery { project_id }).await.map_err(CommandError::port)?;
    Ok(out.worktrees.into_iter().map(CardWorktreeDto::from).collect())
}

#[tauri::command]
pub async fn create_card_worktree(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardWorktreeDto, CommandError> {
    let handler = CreateCardWorktreeHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.worktrees(),
        state.0.worktree_git(),
    );
    let out = handler
        .handle(CreateCardWorktreeQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardWorktreeDto::from(out.worktree))
}

#[tauri::command]
pub async fn remove_card_worktree(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    force: bool,
) -> Result<(), CommandError> {
    let handler = RemoveCardWorktreeHandler::new(
        state.0.projects(),
        state.0.worktrees(),
        state.0.worktree_git(),
    );
    handler
        .handle(RemoveCardWorktreeQuery { project_id, card_id, force })
        .await
        .map_err(CommandError::port)
}
