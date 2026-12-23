//! Tauri IPC for flow gates, approvals, questions, and worktrees.

use orch_application::flow::use_cases::answer_agent_question::{
    AnswerAgentQuestionHandler, AnswerAgentQuestionQuery,
};
use orch_application::flow::use_cases::decide_approval::{
    DecideApprovalHandler, DecideApprovalQuery,
};
use orch_application::flow::use_cases::dismiss_agent_question::{
    DismissAgentQuestionHandler, DismissAgentQuestionQuery,
};
use orch_application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesQuery;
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
use orch_contracts::flow::{
    AgentQuestionDto, AnswerAgentQuestionBody, ApprovalDto, DecideApprovalBody, GateEvaluationDto,
    RequestApprovalBody,
};
use orch_contracts::worktree::CardWorktreeDto;

use super::{AppRuntime, CommandError};

/// Evaluates guardrail checks for one card.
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

/// Lists approval requests, optionally scoped to one card.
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

/// Opens a new approval request on a card.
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

/// Approves, denies, or revokes an approval request.
#[tauri::command]
pub async fn decide_approval(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    approval_id: String,
    body: DecideApprovalBody,
) -> Result<ApprovalDto, CommandError> {
    let handler = DecideApprovalHandler::new(state.0.approvals(), state.0.clock());
    let out = handler
        .handle(DecideApprovalQuery {
            project_id,
            approval_id,
            decision: body.decision,
            decided_by: body.decided_by,
            rationale: body.rationale,
        })
        .await
        .map_err(CommandError::port)?;
    Ok(ApprovalDto::from(out.approval))
}

/// Lists agent questions, optionally scoped to one card.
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

/// Answers an open agent question.
#[tauri::command]
pub async fn answer_agent_question(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    question_id: String,
    body: AnswerAgentQuestionBody,
) -> Result<AgentQuestionDto, CommandError> {
    let handler = AnswerAgentQuestionHandler::new(state.0.agent_questions(), state.0.clock());
    let out = handler
        .handle(AnswerAgentQuestionQuery { project_id, question_id, answer: body.answer })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentQuestionDto::from(out.question))
}

/// Dismisses an open agent question without answering.
#[tauri::command]
pub async fn dismiss_agent_question(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    question_id: String,
) -> Result<AgentQuestionDto, CommandError> {
    let handler = DismissAgentQuestionHandler::new(state.0.agent_questions(), state.0.clock());
    let out = handler
        .handle(DismissAgentQuestionQuery { project_id, question_id })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentQuestionDto::from(out.question))
}

/// Lists card git worktrees for a project.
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

/// Creates a dedicated git worktree for a card.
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

/// Removes a card worktree (optionally forcing dirty trees).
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
