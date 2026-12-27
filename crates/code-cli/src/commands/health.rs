use application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use bootstrap::Runtime;
use contracts::system::SystemHealthDto;

/// Runs `cs health`.
pub fn run(runtime: &Runtime) {
    let handler = GetSystemHealthHandler::new(runtime.clock());
    let dto = SystemHealthDto::from(handler.handle(GetSystemHealthQuery));
    println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
}
