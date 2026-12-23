//! Shared Tauri Specta IPC registry for the desktop shell and bindings export.

use orch_contracts::agent::AgentsChangedEvent;
use orch_contracts::terminal::TerminalOutputEventDto;
use tauri_specta::{Builder, collect_commands, collect_events};

use crate::commands;

/// Builds the Specta IPC registry used by [`crate::run`] and `export_bindings`.
pub fn ipc_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::health::get_system_health,
            commands::agents::detect_installed_agents,
            commands::agents::rescan_installed_agents,
            commands::agents::sync_agent_rules,
            commands::projects::list_projects,
            commands::projects::register_project,
            commands::projects::remove_project,
            commands::projects::pick_project_directory,
            commands::doctor::run_doctor,
            commands::doctor::run_project_doctor,
            commands::project_init::analyze_project,
            commands::project_init::initialize_project,
            commands::git::get_project_git_status,
            commands::git::stage_files,
            commands::git::unstage_files,
            commands::git::commit_changes,
            commands::board::get_board,
            commands::board::create_card,
            commands::board::update_card,
            commands::board::move_card,
            commands::board::delete_card,
            commands::sprints::list_project_sprints,
            commands::sprints::create_project_sprint,
            commands::sprints::get_project_sprint,
            commands::sprints::update_project_sprint,
            commands::sprints::delete_project_sprint,
            commands::sprints::project_sprint_report,
            commands::sprints::list_global_sprints,
            commands::sprints::create_global_sprint,
            commands::sprints::update_global_sprint,
            commands::sprints::delete_global_sprint,
            commands::sprints::global_sprint_report,
            commands::knowledge::list_adrs,
            commands::knowledge::create_adr,
            commands::knowledge::get_adr,
            commands::knowledge::update_adr,
            commands::knowledge::delete_adr,
            commands::knowledge::list_rules,
            commands::knowledge::create_rule,
            commands::knowledge::update_rule,
            commands::knowledge::delete_rule,
            commands::knowledge::list_memories,
            commands::knowledge::create_memory,
            commands::knowledge::update_memory,
            commands::knowledge::delete_memory,
            commands::rag::create_standalone_rag_project,
            commands::rag::get_rag_status,
            commands::rag::update_rag_config,
            commands::rag::reindex_project_rag,
            commands::rag::search_project_rag,
            commands::mcp::list_mcp_servers,
            commands::mcp::add_mcp_server,
            commands::mcp::update_mcp_server,
            commands::mcp::delete_mcp_server,
            commands::mcp::probe_mcp_server,
            commands::mcp::get_mcp_rag_exposure,
            commands::mcp::set_mcp_rag_exposure,
            commands::terminal::start_terminal_session,
            commands::terminal::write_terminal_input,
            commands::terminal::resize_terminal,
            commands::terminal::stop_terminal_session,
        ])
        .events(collect_events![TerminalOutputEventDto, AgentsChangedEvent])
}
