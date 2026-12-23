use orch_application::agent::use_cases::detect_installed_agents::{
    DetectInstalledAgentsHandler, DetectInstalledAgentsQuery,
};
use orch_bootstrap::build_runtime;
use orch_contracts::agent::DetectedAgentDto;

/// Runs `orch agents detect`.
pub async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = build_runtime().await?;
    let handler = DetectInstalledAgentsHandler::new(runtime.agents());
    let out = handler.handle(DetectInstalledAgentsQuery).await?;
    let dtos: Vec<DetectedAgentDto> = out.agents.into_iter().map(Into::into).collect();
    println!("{}", serde_json::to_string_pretty(&dtos)?);
    Ok(())
}
