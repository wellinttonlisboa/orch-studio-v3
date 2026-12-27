use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::system::SystemHealthDto;

/// Runs `orch health`.
pub fn run(runtime: &OrchRuntime) {
    let handler = GetSystemHealthHandler::new(runtime.clock());
    let dto = SystemHealthDto::from(handler.handle(GetSystemHealthQuery));
    println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
}
