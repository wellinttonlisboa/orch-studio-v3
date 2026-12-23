use orch_application::read_model::use_cases::{SearchWorkspaceHandler, SearchWorkspaceQuery};
use orch_bootstrap::OrchRuntime;
use orch_contracts::read_model::WorkspaceSearchHitDto;

pub async fn run(rt: &OrchRuntime, query: String, project: Option<String>, json: bool) {
    let handler = SearchWorkspaceHandler::new(rt.read_model_index(), rt.projects());
    match handler.handle(SearchWorkspaceQuery { query, project_id: project, limit: 25 }).await {
        Ok(out) => {
            if json {
                let dtos: Vec<WorkspaceSearchHitDto> =
                    out.hits.into_iter().map(Into::into).collect();
                println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
            } else {
                for hit in out.hits {
                    println!(
                        "{} [{}] {} — {}",
                        hit.project_id().as_str(),
                        hit.kind().as_str(),
                        hit.title(),
                        hit.snippet()
                    );
                }
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
