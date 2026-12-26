//! Interactive permission approval routes (PR-02).

use std::convert::Infallible;

use axum::extract::{Path, Query, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use orch_application::permissions::use_cases::{
    DecideInteractiveApprovalHandler, DecideInteractiveApprovalQuery,
    EvaluateInteractivePermissionHandler, EvaluateInteractivePermissionQuery,
    ListInteractiveApprovalsHandler, ListInteractiveApprovalsQuery,
};
use orch_contracts::permissions::{
    DecideInteractiveApprovalBody, EvaluateInteractivePermissionBody,
    EvaluateInteractivePermissionResultDto, InteractiveApprovalDto, InteractiveApprovalEventDto,
};
use orch_domain::{
    AgentProfileSlug, CardStage, InteractiveApprovalDecision, InteractiveApprovalStatus,
    PermissionEvaluation, ProjectId, RequestedAction, RequestedActionKind,
};
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v3/approvals", get(list_approvals).post(evaluate_permission))
        .route("/api/v3/approvals/{id}/decide", post(decide_approval))
        .route("/api/v3/events/approvals", get(approvals_events))
}

#[derive(Debug, Deserialize)]
struct ListApprovalsQuery {
    project_id: Option<String>,
    status: Option<String>,
}

async fn list_approvals(
    State(state): State<AppState>,
    Query(query): Query<ListApprovalsQuery>,
) -> Result<Json<Vec<InteractiveApprovalDto>>, ApiError> {
    let project_id = match query.project_id {
        None => None,
        Some(raw) => Some(ProjectId::new(raw).map_err(|e| {
            ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
        })?),
    };
    let status = match query.status {
        None => None,
        Some(token) => Some(InteractiveApprovalStatus::from_str_token(&token).map_err(|e| {
            ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
        })?),
    };
    let handler = ListInteractiveApprovalsHandler::new(state.runtime.interactive_approvals());
    let out = handler.handle(ListInteractiveApprovalsQuery { project_id, status }).await?;
    Ok(Json(out.items.into_iter().map(InteractiveApprovalDto::from).collect()))
}

async fn evaluate_permission(
    State(state): State<AppState>,
    Json(body): Json<EvaluateInteractivePermissionBody>,
) -> Result<Json<EvaluateInteractivePermissionResultDto>, ApiError> {
    let project_id = match body.project_id {
        None => None,
        Some(raw) => Some(ProjectId::new(raw).map_err(|e| {
            ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
        })?),
    };
    let agent_profile_slug = AgentProfileSlug::new(body.agent_profile_slug).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let stage = CardStage::from_work_token(&body.stage).ok_or_else(|| {
        ApiError(orch_application::shared::ports::PortError::Validation(format!(
            "invalid stage: {}",
            body.stage
        )))
    })?;
    let action_kind = RequestedActionKind::from_str_token(&body.action_kind).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let action =
        RequestedAction::new(action_kind, body.target, body.command_or_detail, body.risk_rationale);
    let handler = EvaluateInteractivePermissionHandler::new(
        state.runtime.agent_profiles(),
        state.runtime.interactive_approvals(),
        state.runtime.session_permission_grants(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(EvaluateInteractivePermissionQuery {
            project_id,
            agent_profile_slug,
            stage,
            action,
        })
        .await?;
    if let Some(saved) = &out.saved_approval {
        let _ = state.approval_events.send(InteractiveApprovalEventDto {
            kind: "created".to_owned(),
            approval: InteractiveApprovalDto::from(saved),
        });
    }
    let dto = match out.evaluation {
        PermissionEvaluation::Allowed => EvaluateInteractivePermissionResultDto::allowed(),
        PermissionEvaluation::ApprovalRequired(request) => {
            EvaluateInteractivePermissionResultDto::approval_required(InteractiveApprovalDto::from(
                request.as_ref(),
            ))
        }
    };
    Ok(Json(dto))
}

async fn decide_approval(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<DecideInteractiveApprovalBody>,
) -> Result<Json<InteractiveApprovalDto>, ApiError> {
    let decision = InteractiveApprovalDecision::from_str_token(&body.decision).map_err(|e| {
        ApiError(orch_application::shared::ports::PortError::Validation(e.to_string()))
    })?;
    let handler = DecideInteractiveApprovalHandler::new(
        state.runtime.interactive_approvals(),
        state.runtime.session_permission_grants(),
        state.runtime.clock(),
    );
    let out = handler
        .handle(DecideInteractiveApprovalQuery {
            approval_id: id,
            decision,
            decided_by: body.decided_by,
            rationale: body.rationale,
        })
        .await?;
    let _ = state.approval_events.send(InteractiveApprovalEventDto {
        kind: "decided".to_owned(),
        approval: InteractiveApprovalDto::from(&out.approval),
    });
    Ok(Json(InteractiveApprovalDto::from(out.approval)))
}

async fn approvals_events(
    State(state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let receiver = state.approval_events.subscribe();
    let stream = BroadcastStream::new(receiver).filter_map(|message| {
        let event = message.ok()?;
        let data = serde_json::to_string(&event).unwrap_or_else(|_| "{}".to_owned());
        let event_name = match event.kind.as_str() {
            "created" => "approval_created",
            "decided" => "approval_decided",
            other => other,
        };
        Some(Ok(Event::default().event(event_name).data(data)))
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::new().interval(std::time::Duration::from_secs(15)).text("keepalive"))
}
