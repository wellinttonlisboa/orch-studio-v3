//! Card orchestration IPC commands.
#![allow(missing_docs)]

use orch_application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use orch_application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use orch_application::board::use_cases::read_card_artifact::{
    ReadCardArtifactHandler, ReadCardArtifactQuery,
};
use orch_application::board::use_cases::reconcile_card::{
    ReconcileCardHandler, ReconcileCardQuery,
};
use orch_application::board::use_cases::save_card_artifact::{
    SaveCardArtifactHandler, SaveCardArtifactQuery,
};
use orch_application::board::use_cases::start_card_phase_run::{
    StartCardPhaseRunHandler, StartCardPhaseRunQuery,
};
use orch_application::board::use_cases::stop_card_live_run::{
    StopCardLiveRunHandler, StopCardLiveRunQuery,
};
use orch_contracts::board::{AgentRunSnapshotDto, CardArtifactDto, CardDto, CardReconcileDto};

use super::{AppRuntime, CommandError};

#[tauri::command]
pub async fn reconcile_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardReconcileDto, CommandError> {
    let handler = ReconcileCardHandler::new(
        state.0.boards(),
        state.0.card_artifacts(),
        state.0.agent_run_registry(),
    );
    let out = handler
        .handle(ReconcileCardQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardReconcileDto::new(
        out.phase,
        out.active_phases,
        out.skipped_phases,
        out.has_spec,
        out.has_plan,
        out.has_tasks,
        out.has_prompts,
        out.pending_gate,
        out.next_activity,
    ))
}

#[tauri::command]
pub async fn read_card_artifact(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    relative_path: String,
) -> Result<CardArtifactDto, CommandError> {
    let handler = ReadCardArtifactHandler::new(state.0.boards(), state.0.card_artifacts());
    let out = handler
        .handle(ReadCardArtifactQuery { project_id, card_id, relative_path: relative_path.clone() })
        .await
        .map_err(CommandError::port)?;
    Ok(CardArtifactDto { relative_path, content: out.content })
}

#[tauri::command]
pub async fn save_card_artifact(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    relative_path: String,
    content: String,
) -> Result<(), CommandError> {
    let handler = SaveCardArtifactHandler::new(state.0.boards(), state.0.card_artifacts());
    handler
        .handle(SaveCardArtifactQuery { project_id, card_id, relative_path, content })
        .await
        .map_err(CommandError::port)
}

#[tauri::command]
pub async fn approve_card_gate(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    gate: String,
) -> Result<CardDto, CommandError> {
    let handler = ApproveCardGateHandler::new(state.0.boards());
    let out = handler
        .handle(ApproveCardGateQuery { project_id, card_id, gate })
        .await
        .map_err(CommandError::port)?;
    Ok(CardDto::from(out.card))
}

#[tauri::command]
pub async fn start_card_phase_run(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    provider_slug: String,
    phase: Option<String>,
    prompt: Option<String>,
) -> Result<AgentRunSnapshotDto, CommandError> {
    let handler = StartCardPhaseRunHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.agent_run_executor(),
        state.0.agent_run_registry(),
    );
    let out = handler
        .handle(StartCardPhaseRunQuery { project_id, card_id, phase, provider_slug, prompt })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentRunSnapshotDto::from(out.snapshot))
}

#[tauri::command]
pub async fn get_card_live_run(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<Option<AgentRunSnapshotDto>, CommandError> {
    let handler = GetCardLiveRunHandler::new(state.0.agent_run_registry());
    let out = handler
        .handle(GetCardLiveRunQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(out.snapshot.map(AgentRunSnapshotDto::from))
}

#[tauri::command]
pub async fn stop_card_live_run(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<AgentRunSnapshotDto, CommandError> {
    let handler = StopCardLiveRunHandler::new(
        state.0.boards(),
        state.0.agent_run_executor(),
        state.0.agent_run_registry(),
    );
    let out = handler
        .handle(StopCardLiveRunQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentRunSnapshotDto::from(out.snapshot))
}
