use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_bootstrap::OrchRuntime;
use orch_contracts::board::BoardDto;

pub async fn run(runtime: &OrchRuntime, project_id: String) {
    let handler = GetBoardHandler::new(runtime.projects(), runtime.boards());
    match handler.handle(GetBoardQuery { project_id }).await {
        Ok(out) => {
            let dto = BoardDto::from(out.board);
            println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
