use orch_application::rag::use_cases::{
    GetRagStatusHandler, GetRagStatusQuery, ReindexProjectRagHandler, ReindexProjectRagQuery,
    SearchProjectRagHandler, SearchProjectRagQuery, UpdateRagConfigHandler, UpdateRagConfigQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::rag::{RagConfigDto, RagIndexStatusDto, RagSearchHitDto, RagStatusDto};
use serde::Serialize;

use super::rag_cli::RagCommands;

pub async fn run(rt: &OrchRuntime, command: RagCommands) {
    match command {
        RagCommands::Status { project_id, json } => {
            let out = GetRagStatusHandler::new(rt.projects(), rt.rag())
                .handle(GetRagStatusQuery { project_id })
                .await;
            print_result(json, out.map(RagStatusDto::from));
        }
        RagCommands::Enable { project_id, json } => {
            toggle_enabled(rt, project_id, true, json).await;
        }
        RagCommands::Disable { project_id, json } => {
            toggle_enabled(rt, project_id, false, json).await;
        }
        RagCommands::Reindex { project_id, json } => {
            let out = ReindexProjectRagHandler::new(rt.projects(), rt.rag(), rt.rag_index())
                .handle(ReindexProjectRagQuery { project_id })
                .await
                .map(|value| RagIndexStatusDto::from(value.status));
            print_result(json, out);
        }
        RagCommands::Search { project_id, query, limit, json } => {
            let out = SearchProjectRagHandler::new(rt.projects(), rt.rag(), rt.rag_index())
                .handle(SearchProjectRagQuery { project_id, query, limit })
                .await
                .map(|value| {
                    value
                        .hits
                        .into_iter()
                        .map(RagSearchHitDto::from)
                        .collect::<Vec<_>>()
                });
            print_result(json, out);
        }
    }
}

async fn toggle_enabled(rt: &OrchRuntime, project_id: String, enabled: bool, json: bool) {
    let status = GetRagStatusHandler::new(rt.projects(), rt.rag())
        .handle(GetRagStatusQuery { project_id: project_id.clone() })
        .await;
    let out = match status {
        Ok(current) => {
            let config = current.config.with_enabled(enabled);
            UpdateRagConfigHandler::new(rt.projects(), rt.rag())
                .handle(UpdateRagConfigQuery {
                    project_id,
                    enabled: config.enabled(),
                    chunk_size: config.chunk_size(),
                    chunk_overlap: config.chunk_overlap(),
                    include_globs: config.include_globs().to_vec(),
                    exclude_globs: config.exclude_globs().to_vec(),
                })
                .await
                .map(|saved| RagStatusDto {
                    config: RagConfigDto::from(saved.config),
                    status: RagIndexStatusDto::from(current.status),
                })
        }
        Err(err) => Err(err),
    };
    print_result(json, out);
}

fn print_result<T: Serialize + std::fmt::Debug>(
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