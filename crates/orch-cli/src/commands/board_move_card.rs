use orch_application::board::use_cases::move_card::MoveCardQuery;
use orch_bootstrap::OrchRuntime;

pub async fn run(runtime: &OrchRuntime, project_id: String, card_id: String, status: String) {
    let handler = runtime.move_card_handler();
    if let Err(err) =
        handler.handle(MoveCardQuery { project_id, card_id, status, force_override: false }).await
    {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
