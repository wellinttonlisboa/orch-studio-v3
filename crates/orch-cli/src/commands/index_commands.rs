use orch_application::read_model::use_cases::{
    GetReadModelStatusHandler, GetReadModelStatusQuery, RebuildReadModelHandler,
    RebuildReadModelQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::read_model::ReadModelStatusDto;

use super::index_cli::IndexCommands;

pub async fn run(rt: &OrchRuntime, command: IndexCommands) {
    match command {
        IndexCommands::Status { json } => {
            let handler = GetReadModelStatusHandler::new(rt.read_model_index());
            match handler.handle(GetReadModelStatusQuery).await {
                Ok(out) => emit_status(&ReadModelStatusDto::from(out.status), json),
                Err(err) => fail(err),
            }
        }
        IndexCommands::Rebuild { project, json } => {
            let handler = RebuildReadModelHandler::new(rt.read_model_index(), rt.projects());
            match handler.handle(RebuildReadModelQuery { project_id: project }).await {
                Ok(out) => emit_status(&ReadModelStatusDto::from(out.status), json),
                Err(err) => fail(err),
            }
        }
    }
}

fn emit_status(dto: &ReadModelStatusDto, json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(dto).expect("json"));
    } else {
        println!(
            "schema_version={} projects={} cards={} skills={}",
            dto.schema_version, dto.project_count, dto.card_count, dto.skill_count
        );
    }
}

fn fail(err: orch_application::shared::ports::PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
