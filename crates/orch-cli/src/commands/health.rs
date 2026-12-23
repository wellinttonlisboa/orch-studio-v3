use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_bootstrap::build_runtime;
use orch_contracts::system::SystemHealthDto;

/// Runs `orch health`.
pub async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = build_runtime().await?;
    let handler = GetSystemHealthHandler::new(runtime.clock());
    let dto = SystemHealthDto::from(handler.handle(GetSystemHealthQuery));
    println!("{}", serde_json::to_string_pretty(&dto)?);
    Ok(())
}
