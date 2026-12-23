use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::flow::use_cases::answer_agent_question::{
    AnswerAgentQuestionHandler, AnswerAgentQuestionQuery,
};
use orch_application::flow::use_cases::ask_agent_question::{
    AskAgentQuestionHandler, AskAgentQuestionQuery,
};
use orch_application::flow::use_cases::decide_approval::{
    DecideApprovalHandler, DecideApprovalQuery,
};
use orch_application::flow::use_cases::dismiss_agent_question::{
    DismissAgentQuestionHandler, DismissAgentQuestionQuery,
};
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
use orch_contracts::flow::{
    AgentQuestionDto, ApprovalDto, AskAgentQuestionBody, DecideApprovalBody, GateEvaluationDto,
    RequestApprovalBody,
};
use orch_contracts::worktree::CardWorktreeDto;
use orch_domain::AgentQuestionChoice;
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{id}/cards/{card_id}/gates/evaluate", post(evaluate_gates))
        .route("/api/projects/{id}/approvals", get(list_approvals).post(request_approval))
        .route("/api/projects/{id}/approvals/{approval_id}/decide", post(decide_approval))
        .route("/api/projects/{id}/questions", get(list_questions).post(ask_question))
        .route("/api/projects/{id}/questions/{question_id}/answer", post(answer_question))
        .route("/api/projects/{id}/questions/{question_id}/dismiss", post(dismiss_question))
        .route("/api/projects/{id}/worktrees", get(list_worktrees).post(create_worktree))
        .route("/api/projects/{id}/worktrees/{card_id}", axum::routing::delete(remove_worktree))
}

#[derive(Deserialize)]
struct EvaluateGatesBody {
    gate: Option<String>,
}

async fn evaluate_gates(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    body: Option<Json<EvaluateGatesBody>>,
) -> Result<Json<GateEvaluationDto>, ApiError> {
    let gate = body.and_then(|b| b.gate.clone()).unwrap_or_else(|| "complete_card".to_owned());
    let handler = EvaluateCardGatesHandler::new(
        state.runtime.boards(),
        state.runtime.approvals(),
        state.runtime.agent_questions(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
        state.runtime.canonical_rules(),
    );
    let out = handler.handle(EvaluateCardGatesQuery { project_id: id, card_id, gate }).await?;
    Ok(Json(GateEvaluationDto::from(out.evaluation)))
}

#[derive(Deserialize)]
struct ListApprovalsQueryParams {
    card_id: Option<String>,
}

async fn list_approvals(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<ListApprovalsQueryParams>,
) -> Result<Json<Vec<ApprovalDto>>, ApiError> {
    let handler = ListApprovalsHandler::new(state.runtime.approvals());
    let out =
        handler.handle(ListApprovalsQuery { project_id: id, card_id: params.card_id }).await?;
    Ok(Json(out.approvals.into_iter().map(ApprovalDto::from).collect()))
}

async fn request_approval(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<RequestApprovalBody>,
) -> Result<Json<ApprovalDto>, ApiError> {
    let handler = RequestApprovalHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.approvals(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(RequestApprovalQuery {
            project_id: id,
            card_id: body.card_id,
            scope_token: body.scope_token,
            scope_label: body.scope_label,
            required: body.required,
            requested_by: body.requested_by,
        })
        .await?;
    Ok(Json(ApprovalDto::from(out.approval)))
}

async fn decide_approval(
    State(state): State<AppState>,
    Path((id, approval_id)): Path<(String, String)>,
    Json(body): Json<DecideApprovalBody>,
) -> Result<Json<ApprovalDto>, ApiError> {
    let handler = DecideApprovalHandler::new(state.runtime.approvals(), state.runtime.clock());
    let out = handler
        .handle(DecideApprovalQuery {
            project_id: id,
            approval_id,
            decision: body.decision,
            decided_by: body.decided_by,
            rationale: body.rationale,
        })
        .await?;
    Ok(Json(ApprovalDto::from(out.approval)))
}

#[derive(Deserialize)]
struct ListQuestionsQueryParams {
    card_id: Option<String>,
}

async fn list_questions(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<ListQuestionsQueryParams>,
) -> Result<Json<Vec<AgentQuestionDto>>, ApiError> {
    let handler = ListAgentQuestionsHandler::new(state.runtime.agent_questions());
    let out =
        handler.handle(ListAgentQuestionsQuery { project_id: id, card_id: params.card_id }).await?;
    Ok(Json(out.questions.into_iter().map(AgentQuestionDto::from).collect()))
}

async fn ask_question(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AskAgentQuestionBody>,
) -> Result<Json<AgentQuestionDto>, ApiError> {
    let choices = body
        .choices
        .into_iter()
        .map(|c| {
            AgentQuestionChoice::new(c.id, c.label).map_err(|e| {
                ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let handler = AskAgentQuestionHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.agent_questions(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(AskAgentQuestionQuery {
            project_id: id,
            card_id: body.card_id,
            prompt: body.prompt,
            choices,
            blocking: body.blocking,
        })
        .await?;
    Ok(Json(AgentQuestionDto::from(out.question)))
}

#[derive(Deserialize)]
struct AnswerQuestionBody {
    answer: String,
}

async fn answer_question(
    State(state): State<AppState>,
    Path((id, question_id)): Path<(String, String)>,
    Json(body): Json<AnswerQuestionBody>,
) -> Result<Json<AgentQuestionDto>, ApiError> {
    let handler =
        AnswerAgentQuestionHandler::new(state.runtime.agent_questions(), state.runtime.clock());
    let out = handler
        .handle(AnswerAgentQuestionQuery { project_id: id, question_id, answer: body.answer })
        .await?;
    Ok(Json(AgentQuestionDto::from(out.question)))
}

async fn dismiss_question(
    State(state): State<AppState>,
    Path((id, question_id)): Path<(String, String)>,
) -> Result<Json<AgentQuestionDto>, ApiError> {
    let handler =
        DismissAgentQuestionHandler::new(state.runtime.agent_questions(), state.runtime.clock());
    let out = handler.handle(DismissAgentQuestionQuery { project_id: id, question_id }).await?;
    Ok(Json(AgentQuestionDto::from(out.question)))
}

async fn list_worktrees(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<CardWorktreeDto>>, ApiError> {
    let handler = ListWorktreesHandler::new(
        state.runtime.projects(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
    );
    let out = handler.handle(ListWorktreesQuery { project_id: id }).await?;
    Ok(Json(out.worktrees.into_iter().map(CardWorktreeDto::from).collect()))
}

#[derive(Deserialize)]
struct CreateWorktreeBody {
    card_id: String,
}

async fn create_worktree(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<CreateWorktreeBody>>,
) -> Result<Json<CardWorktreeDto>, ApiError> {
    let card_id = body
        .ok_or_else(|| {
            ApiError(orch_application::shared::ports::PortError::Validation(
                "card_id required".into(),
            ))
        })?
        .card_id
        .clone();
    let handler = CreateCardWorktreeHandler::new(
        state.runtime.projects(),
        state.runtime.boards(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
    );
    let out = handler.handle(CreateCardWorktreeQuery { project_id: id, card_id }).await?;
    Ok(Json(CardWorktreeDto::from(out.worktree)))
}

#[derive(Deserialize)]
struct RemoveWorktreeQuery {
    force: Option<bool>,
}

async fn remove_worktree(
    State(state): State<AppState>,
    Path((id, card_id)): Path<(String, String)>,
    Query(query): Query<RemoveWorktreeQuery>,
) -> Result<(), ApiError> {
    let handler = RemoveCardWorktreeHandler::new(
        state.runtime.projects(),
        state.runtime.worktrees(),
        state.runtime.worktree_git(),
    );
    handler
        .handle(RemoveCardWorktreeQuery {
            project_id: id,
            card_id,
            force: query.force.unwrap_or(false),
        })
        .await?;
    Ok(())
}
