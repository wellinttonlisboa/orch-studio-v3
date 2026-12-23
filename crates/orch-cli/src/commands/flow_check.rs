use orch_application::board::use_cases::get_board::{GetBoardHandler, GetBoardQuery};
use orch_application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesQuery;
use orch_bootstrap::OrchRuntime;
use orch_contracts::flow::GateEvaluationDto;
use orch_domain::CardStatus;

pub async fn run(rt: &OrchRuntime, project: String, card: Option<String>, json: bool) {
    if let Some(card_id) = card {
        run_single_card(rt, project, card_id, json).await;
        return;
    }
    run_project_flow(rt, project, json).await;
}

async fn run_single_card(rt: &OrchRuntime, project: String, card_id: String, json: bool) {
    let handler = rt.evaluate_card_gates_handler();
    match handler
        .handle(EvaluateCardGatesQuery {
            project_id: project,
            card_id,
            gate: "complete_card".into(),
        })
        .await
    {
        Ok(out) => emit_evaluation(&out.evaluation, json),
        Err(err) => fail(err),
    }
}

async fn run_project_flow(rt: &OrchRuntime, project_id: String, json: bool) {
    let board_handler = GetBoardHandler::new(rt.projects(), rt.boards());
    let board = match board_handler.handle(GetBoardQuery { project_id: project_id.clone() }).await {
        Ok(out) => out.board,
        Err(err) => fail(err),
    };
    let gate_handler = rt.evaluate_card_gates_handler();
    let mut blocked = Vec::new();
    for card in board.cards() {
        if !matches!(card.status(), CardStatus::InProgress | CardStatus::Blocked) {
            continue;
        }
        match gate_handler
            .handle(EvaluateCardGatesQuery {
                project_id: project_id.clone(),
                card_id: card.id().as_str().to_owned(),
                gate: "complete_card".into(),
            })
            .await
        {
            Ok(out) if out.evaluation.allowed() => {}
            Ok(out) => blocked.push(out.evaluation),
            Err(err) => fail(err),
        }
    }
    if json {
        let dtos: Vec<GateEvaluationDto> =
            blocked.iter().cloned().map(GateEvaluationDto::from).collect();
        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
    } else if blocked.is_empty() {
        println!("allowed=true cards_checked=active");
    } else {
        for evaluation in &blocked {
            println!("blocked card={}", evaluation.card_id().as_str());
            for check in evaluation.checks() {
                println!("  {}: {}", check.id().as_str(), check.verdict().as_str());
            }
        }
        std::process::exit(1);
    }
    if !blocked.is_empty() {
        std::process::exit(1);
    }
}

fn emit_evaluation(evaluation: &orch_domain::GateEvaluation, json: bool) {
    if json {
        let dto = GateEvaluationDto::from(evaluation.clone());
        println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
    } else {
        println!("allowed={}", evaluation.allowed());
        for check in evaluation.checks() {
            println!("{}: {}", check.id().as_str(), check.verdict().as_str());
        }
    }
    if !evaluation.allowed() {
        std::process::exit(1);
    }
}

fn fail(err: orch_application::shared::ports::PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
