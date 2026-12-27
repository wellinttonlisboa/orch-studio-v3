use application::agent::use_cases::inspect_agent_hooks::{
    InspectAgentHooksHandler, InspectAgentHooksQuery,
};
use application::agent::use_cases::install_agent_hooks::{
    InstallAgentHooksHandler, InstallAgentHooksQuery,
};
use application::agent::use_cases::remove_agent_hooks::{
    RemoveAgentHooksHandler, RemoveAgentHooksQuery,
};
use bootstrap::Runtime;
use contracts::agent::HookInstallReportDto;

use crate::texts::fail;

pub async fn run_status(rt: &Runtime, project: String, agent: Option<String>, json: bool) {
    let handler = InspectAgentHooksHandler::new(rt.projects(), rt.agents(), rt.agent_store());
    match handler.handle(InspectAgentHooksQuery { project_id: project, agent_kind: agent }).await {
        Ok(out) => {
            if json {
                let rows: Vec<_> = out
                    .entries
                    .iter()
                    .map(|entry| {
                        serde_json::json!({
                            "kind": entry.kind().as_str(),
                            "installed": entry.installed(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows).expect("json"));
            } else {
                for entry in &out.entries {
                    println!("{} installed={}", entry.kind().as_str(), entry.installed());
                }
            }
        }
        Err(err) => fail(err),
    }
}

pub async fn run_install(rt: &Runtime, project: String, agent: Option<String>, json: bool) {
    run_hook_mut(rt, project, agent, json, true).await;
}

pub async fn run_remove(rt: &Runtime, project: String, agent: Option<String>, json: bool) {
    run_hook_mut(rt, project, agent, json, false).await;
}

async fn run_hook_mut(
    rt: &Runtime,
    project: String,
    agent: Option<String>,
    json: bool,
    install: bool,
) {
    let result = if install {
        InstallAgentHooksHandler::new(
            rt.projects(),
            rt.agents(),
            rt.agent_store(),
            rt.terminal_command(),
        )
        .handle(InstallAgentHooksQuery { project_id: project, agent_kind: agent })
        .await
        .map(|out| HookInstallReportDto::from(out.report))
    } else {
        RemoveAgentHooksHandler::new(rt.projects(), rt.agents(), rt.agent_store())
            .handle(RemoveAgentHooksQuery { project_id: project, agent_kind: agent })
            .await
            .map(|out| HookInstallReportDto::from(out.report))
    };
    match result {
        Ok(dto) => {
            if json {
                println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
            } else {
                for entry in dto.entries {
                    println!("{} {:?}", entry.kind, entry.files);
                }
            }
        }
        Err(err) => fail(err),
    }
}
