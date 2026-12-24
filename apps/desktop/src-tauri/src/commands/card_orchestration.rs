//! Card orchestration IPC commands.

use orch_application::board::use_cases::approve_card_gate::{
    ApproveCardGateHandler, ApproveCardGateQuery,
};
use orch_application::board::use_cases::get_card_live_run::{
    GetCardLiveRunHandler, GetCardLiveRunQuery,
};
use orch_application::board::use_cases::get_card_review_report::{
    GetCardReviewReportHandler, GetCardReviewReportQuery,
};
use orch_application::board::use_cases::read_card_artifact::{
    ReadCardArtifactHandler, ReadCardArtifactQuery,
};
use orch_application::board::use_cases::reconcile_card::{
    ReconcileCardHandler, ReconcileCardQuery,
};
use orch_application::board::use_cases::run_card_review_checks::{
    RunCardReviewChecksHandler, RunCardReviewChecksQuery,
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
use orch_application::board::use_cases::submit_card_verdict::{
    SubmitCardVerdictHandler, SubmitCardVerdictQuery,
};
use orch_application::board::use_cases::subscribe_card_run_events::{
    SubscribeCardRunEventsHandler, SubscribeCardRunEventsQuery,
};
use orch_application::board::use_cases::trigger_card_auto_fix::{
    TriggerCardAutoFixHandler, TriggerCardAutoFixQuery,
};
use orch_contracts::board::{
    AgentRunSnapshotDto, CardArtifactDto, CardDto, CardReconcileDto, CardReconcileParts,
    CardReviewReportDto, CardReviewReportParts,
};
use tauri::AppHandle;

use super::{AgentRunSubscriptions, AppRuntime, CommandError};

/// Returns planner output for a board card.
#[tauri::command]
pub async fn reconcile_card(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardReconcileDto, CommandError> {
    let handler = ReconcileCardHandler::new(
        state.0.boards(),
        state.0.card_artifacts(),
        state.0.card_review_reports(),
        state.0.agent_run_registry(),
    );
    let out = handler
        .handle(ReconcileCardQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardReconcileDto::from(CardReconcileParts {
        phase: out.phase,
        active_phases: out.active_phases,
        skipped_phases: out.skipped_phases,
        has_spec: out.has_spec,
        has_plan: out.has_plan,
        has_tasks: out.has_tasks,
        has_prompts: out.has_prompts,
        pending_gate: out.pending_gate,
        next_activity: out.next_activity,
    }))
}

/// Reads a relative artifact path under the card spec directory.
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

/// Persists artifact content for a card.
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

/// Records human approval for a card gate.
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

/// Starts an agent CLI run for a card phase.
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

/// Returns the active agent run snapshot for a card, if any.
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

/// Stops the active agent run for a card.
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

/// Forwards validated run events to the desktop event channel.
#[tauri::command]
pub async fn subscribe_card_run_events(
    app: AppHandle,
    state: tauri::State<'_, AppRuntime>,
    subscriptions: tauri::State<'_, AgentRunSubscriptions>,
    project_id: String,
    card_id: String,
    run_id: String,
) -> Result<(), CommandError> {
    let handler = SubscribeCardRunEventsHandler::new(
        state.0.agent_run_registry(),
        state.0.agent_run_executor(),
    );
    let out = handler
        .handle(SubscribeCardRunEventsQuery {
            project_id: project_id.clone(),
            card_id: card_id.clone(),
            run_id: run_id.clone(),
        })
        .await
        .map_err(CommandError::port)?;
    subscriptions.start(app, project_id, card_id, run_id, out.receiver).await;
    Ok(())
}

/// Returns the guided review report for a card.
#[tauri::command]
pub async fn get_card_review_report(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardReviewReportDto, CommandError> {
    let handler = GetCardReviewReportHandler::new(
        state.0.boards(),
        state.0.card_artifacts(),
        state.0.card_review_reports(),
    );
    let out = handler
        .handle(GetCardReviewReportQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardReviewReportDto::from(CardReviewReportParts {
        report: out.report,
        has_review_markdown: out.has_review_markdown,
        gate4_approved: out.gate4_approved,
    }))
}

/// Runs test and scan checks for guided review.
#[tauri::command]
pub async fn run_card_review_checks(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
) -> Result<CardReviewReportDto, CommandError> {
    let handler = RunCardReviewChecksHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.worktrees(),
        state.0.card_review_checks(),
        state.0.card_review_git_diff(),
        state.0.card_review_reports(),
    );
    let out = handler
        .handle(RunCardReviewChecksQuery { project_id, card_id })
        .await
        .map_err(CommandError::port)?;
    Ok(CardReviewReportDto::from(CardReviewReportParts {
        report: out.report,
        has_review_markdown: out.has_review_markdown,
        gate4_approved: out.gate4_approved,
    }))
}

/// Triggers an auto-fix iteration for blocker/major findings.
#[tauri::command]
pub async fn trigger_card_auto_fix(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    provider_slug: String,
) -> Result<AgentRunSnapshotDto, CommandError> {
    let handler = TriggerCardAutoFixHandler::new(
        state.0.projects(),
        state.0.boards(),
        state.0.card_review_reports(),
        state.0.agent_run_executor(),
        state.0.agent_run_registry(),
    );
    let out = handler
        .handle(TriggerCardAutoFixQuery { project_id, card_id, provider_slug })
        .await
        .map_err(CommandError::port)?;
    Ok(AgentRunSnapshotDto::from(out.run))
}

/// Submits Gate 4 verdict for a card.
#[tauri::command]
pub async fn submit_card_verdict(
    state: tauri::State<'_, AppRuntime>,
    project_id: String,
    card_id: String,
    verdict: String,
    notes: Option<String>,
) -> Result<CardDto, CommandError> {
    let handler = SubmitCardVerdictHandler::new(state.0.boards(), state.0.card_review_reports());
    let out = handler
        .handle(SubmitCardVerdictQuery { project_id, card_id, verdict, notes })
        .await
        .map_err(CommandError::port)?;
    Ok(CardDto::from(out.card))
}

/// Cancels background forwarding for a run id.
#[tauri::command]
pub async fn unsubscribe_card_run_events(
    subscriptions: tauri::State<'_, AgentRunSubscriptions>,
    run_id: String,
) -> Result<(), CommandError> {
    subscriptions.stop(&run_id).await;
    Ok(())
}
