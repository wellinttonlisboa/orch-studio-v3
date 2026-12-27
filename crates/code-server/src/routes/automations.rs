use application::automations::use_cases::{
    DeleteEventTriggerHandler, DeleteEventTriggerQuery, DeleteScheduledRoutineHandler,
    DeleteScheduledRoutineQuery, ListAutomationRunsHandler, ListAutomationRunsQuery,
    ListEventTriggersHandler, ListEventTriggersQuery, ListScheduledRoutinesHandler,
    ListScheduledRoutinesQuery, PreviewScheduleHandler, RunScheduledRoutineNowQuery,
    UpsertEventTriggerHandler, UpsertEventTriggerQuery, UpsertScheduledRoutineHandler,
    UpsertScheduledRoutineQuery,
};
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use contracts::automations::{
    AutomationRunDto, EventTriggerDto, SchedulePreviewDto, ScheduledRoutineDto,
    UpsertEventTriggerBody, UpsertScheduledRoutineBody,
};
use serde::Deserialize;

use crate::routes::api_error::ApiError;
use crate::state::AppState;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/automations/event-triggers",
            get(list_event_triggers).put(upsert_event_trigger),
        )
        .route("/api/automations/event-triggers/{trigger_id}", delete(delete_event_trigger))
        .route(
            "/api/automations/scheduled-routines",
            get(list_scheduled_routines).put(upsert_scheduled_routine),
        )
        .route("/api/automations/scheduled-routines/{routine_id}", delete(delete_scheduled_routine))
        .route("/api/automations/scheduled-routines/{routine_id}/run", post(run_scheduled_routine))
        .route("/api/automations/schedule-preview", get(preview_schedule))
        .route("/api/automations/runs", get(list_automation_runs))
}

#[derive(Deserialize)]
struct ListEventTriggersParams {
    project_id: Option<String>,
    event_kind: Option<String>,
}

async fn list_event_triggers(
    State(state): State<AppState>,
    Query(params): Query<ListEventTriggersParams>,
) -> Result<Json<Vec<EventTriggerDto>>, ApiError> {
    let handler = ListEventTriggersHandler::new(state.runtime.event_triggers());
    let out = handler
        .handle(ListEventTriggersQuery {
            project_id: params.project_id,
            event_kind: params.event_kind,
        })
        .await?;
    Ok(Json(out.triggers.iter().map(EventTriggerDto::from).collect()))
}

async fn upsert_event_trigger(
    State(state): State<AppState>,
    Json(body): Json<UpsertEventTriggerBody>,
) -> Result<Json<EventTriggerDto>, ApiError> {
    let handler =
        UpsertEventTriggerHandler::new(state.runtime.event_triggers(), state.runtime.clock());
    let trigger_id = body.id.clone();
    handler
        .handle(UpsertEventTriggerQuery {
            id: body.id,
            project_id: body.project_id.clone(),
            name: body.name.clone(),
            event_kind: body.event_kind.clone(),
            stage_filter: body.stage_filter.clone(),
            action_kind: body.action_kind.clone(),
            action_payload: body.action_payload.clone(),
            enabled: body.enabled,
        })
        .await?;
    let listed = ListEventTriggersHandler::new(state.runtime.event_triggers())
        .handle(ListEventTriggersQuery {
            project_id: body.project_id,
            event_kind: Some(body.event_kind),
        })
        .await?;
    let trigger =
        listed.triggers.into_iter().find(|t| t.id().as_str() == trigger_id).ok_or_else(|| {
            ApiError::from(application::shared::ports::PortError::Repository(
                "record missing after it was saved".to_owned(),
            ))
        })?;
    Ok(Json(EventTriggerDto::from(&trigger)))
}

async fn delete_event_trigger(
    State(state): State<AppState>,
    Path(trigger_id): Path<String>,
) -> Result<(), ApiError> {
    let handler = DeleteEventTriggerHandler::new(state.runtime.event_triggers());
    handler.handle(DeleteEventTriggerQuery { trigger_id }).await?;
    Ok(())
}

#[derive(Deserialize)]
struct ListScheduledRoutinesParams {
    project_id: Option<String>,
}

async fn list_scheduled_routines(
    State(state): State<AppState>,
    Query(params): Query<ListScheduledRoutinesParams>,
) -> Result<Json<Vec<ScheduledRoutineDto>>, ApiError> {
    let handler = ListScheduledRoutinesHandler::new(state.runtime.scheduled_routines());
    let out = handler.handle(ListScheduledRoutinesQuery { project_id: params.project_id }).await?;
    Ok(Json(out.routines.iter().map(ScheduledRoutineDto::from).collect()))
}

async fn upsert_scheduled_routine(
    State(state): State<AppState>,
    Json(body): Json<UpsertScheduledRoutineBody>,
) -> Result<Json<ScheduledRoutineDto>, ApiError> {
    let handler = UpsertScheduledRoutineHandler::new(
        state.runtime.scheduled_routines(),
        state.runtime.routine_calendar(),
        state.runtime.clock(),
    );
    let routine_id = body.id.clone();
    handler
        .handle(UpsertScheduledRoutineQuery {
            id: body.id,
            project_id: body.project_id.clone(),
            name: body.name.clone(),
            cron_expression: body.cron_expression.clone(),
            action_kind: body.action_kind.clone(),
            action_payload: body.action_payload.clone(),
            enabled: body.enabled,
        })
        .await?;
    let listed = ListScheduledRoutinesHandler::new(state.runtime.scheduled_routines())
        .handle(ListScheduledRoutinesQuery { project_id: body.project_id })
        .await?;
    let routine =
        listed.routines.into_iter().find(|r| r.id().as_str() == routine_id).ok_or_else(|| {
            ApiError::from(application::shared::ports::PortError::Repository(
                "record missing after it was saved".to_owned(),
            ))
        })?;
    Ok(Json(ScheduledRoutineDto::from(&routine)))
}

#[derive(Deserialize)]
struct PreviewScheduleParams {
    schedule: String,
}

async fn preview_schedule(
    State(state): State<AppState>,
    Query(params): Query<PreviewScheduleParams>,
) -> Result<Json<SchedulePreviewDto>, ApiError> {
    let runtime = &state.runtime;
    let handler = PreviewScheduleHandler::new(runtime.routine_calendar(), runtime.clock());
    Ok(Json(SchedulePreviewDto { next_runs_unix_ms: handler.handle(&params.schedule)? }))
}

async fn delete_scheduled_routine(
    State(state): State<AppState>,
    Path(routine_id): Path<String>,
) -> Result<(), ApiError> {
    let handler = DeleteScheduledRoutineHandler::new(state.runtime.scheduled_routines());
    handler.handle(DeleteScheduledRoutineQuery { routine_id }).await?;
    Ok(())
}

async fn run_scheduled_routine(
    State(state): State<AppState>,
    Path(routine_id): Path<String>,
) -> Result<Json<AutomationRunDto>, ApiError> {
    let handler = state.runtime.run_scheduled_routine_handler();
    let out = handler.handle(RunScheduledRoutineNowQuery { routine_id }).await?;
    Ok(Json(AutomationRunDto::from(&out.run)))
}

#[derive(Deserialize)]
struct ListAutomationRunsParams {
    project_id: Option<String>,
    source_kind: Option<String>,
    limit: Option<u32>,
}

async fn list_automation_runs(
    State(state): State<AppState>,
    Query(params): Query<ListAutomationRunsParams>,
) -> Result<Json<Vec<AutomationRunDto>>, ApiError> {
    let handler = ListAutomationRunsHandler::new(state.runtime.automation_runs());
    let out = handler
        .handle(ListAutomationRunsQuery {
            project_id: params.project_id,
            source_kind: params.source_kind,
            limit: params.limit.unwrap_or(50),
        })
        .await?;
    Ok(Json(out.runs.iter().map(AutomationRunDto::from).collect()))
}
