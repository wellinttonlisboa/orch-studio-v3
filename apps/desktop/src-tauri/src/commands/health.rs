//! Tauri IPC command.
use orch_application::system::use_cases::get_system_health::{
    GetSystemHealthHandler, GetSystemHealthQuery,
};
use orch_contracts::system::SystemHealthDto;

use super::AppRuntime;

/// `GET /api/health` equivalent over IPC.
#[tauri::command]
pub fn get_system_health(state: tauri::State<'_, AppRuntime>) -> SystemHealthDto {
    let handler = GetSystemHealthHandler::new(state.0.clock());
    SystemHealthDto::from(handler.handle(GetSystemHealthQuery))
}
