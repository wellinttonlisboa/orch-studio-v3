use orch_application::flow::use_cases::evaluate_card_gates::{
    EvaluateCardGatesHandler, EvaluateCardGatesQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::flow::GateEvaluationDto;

pub async fn run(rt: &OrchRuntime, project: String, card: Option<String>, json: bool) {
    let card_id = card.unwrap_or_else(|| {
        eprintln!("--card is required for flow check");
        std::process::exit(1);
    });
    let handler = EvaluateCardGatesHandler::new(
        rt.boards(),
        rt.approvals(),
        rt.agent_questions(),
        rt.worktrees(),
        rt.worktree_git(),
        rt.canonical_rules(),
    );
    match handler
        .handle(EvaluateCardGatesQuery {
            project_id: project,
            card_id,
            gate: "complete_card".into(),
        })
        .await
    {
        Ok(out) => {
            if json {
                let dto = GateEvaluationDto::from(out.evaluation);
                println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
            } else {
                println!("allowed={}", out.evaluation.allowed());
                for check in out.evaluation.checks() {
                    println!("{}: {}", check.id().as_str(), check.verdict().as_str());
                }
            }
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}