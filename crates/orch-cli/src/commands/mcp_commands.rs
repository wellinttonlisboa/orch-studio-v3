use orch_application::mcp::use_cases::{
    ListMcpServersHandler, ListMcpServersQuery, McpScopeInput, McpTransportInput,
    ProbeMcpServerHandler, ProbeMcpServerQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::mcp::{McpProbeResultDto, McpServerDto};

use super::mcp_cli::McpCommands;
use super::mcp_serve;

pub async fn run(rt: &OrchRuntime, command: McpCommands) {
    match command {
        McpCommands::List { project, json } => {
            let out = ListMcpServersHandler::new(rt.projects(), rt.mcp_servers())
                .handle(ListMcpServersQuery { scope: McpScopeInput { project_id: project } })
                .await
                .map(|value| {
                    value.servers.into_iter().map(McpServerDto::from).collect::<Vec<_>>()
                });
            print_json_or_debug(json, out);
        }
        McpCommands::Probe { kind, command, url, args, json } => {
            let transport = McpTransportInput {
                kind,
                command,
                args,
                env: vec![],
                url,
                headers: vec![],
            };
            let out = ProbeMcpServerHandler::new(rt.mcp_probe())
                .handle(ProbeMcpServerQuery { transport })
                .await
                .map(|value| McpProbeResultDto::from(value.result));
            print_json_or_debug(json, out);
        }
        McpCommands::Serve(args) => {
            if let Err(err) = mcp_serve::run_stdio(rt, &args) {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
    }
}

fn print_json_or_debug<T: serde::Serialize + std::fmt::Debug>(
    json: bool,
    result: Result<T, orch_application::shared::ports::PortError>,
) {
    match result {
        Ok(value) => {
            if json {
                println!("{}", serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".into()));
            } else {
                println!("{value:?}");
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}