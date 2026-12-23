use orch_application::flow::use_cases::decide_approval::{
    DecideApprovalHandler, DecideApprovalQuery,
};
use orch_application::flow::use_cases::list_approvals::{ListApprovalsHandler, ListApprovalsQuery};
use orch_application::shared::ports::PortError;
use orch_bootstrap::OrchRuntime;
use orch_contracts::flow::ApprovalDto;

pub async fn run(rt: &OrchRuntime, command: super::ApprovalsCommands) {
    match command {
        super::ApprovalsCommands::List { project, card, json } => {
            let handler = ListApprovalsHandler::new(rt.approvals());
            match handler.handle(ListApprovalsQuery { project_id: project, card_id: card }).await {
                Ok(out) => print_approvals(out.approvals, json),
                Err(err) => fail(err),
            }
        }
        super::ApprovalsCommands::Approve { project, approval, by, rationale, json } => {
            decide(rt, project, approval, "approve", by, rationale, json).await;
        }
        super::ApprovalsCommands::Deny { project, approval, by, rationale, json } => {
            decide(rt, project, approval, "deny", by, rationale, json).await;
        }
    }
}

async fn decide(
    rt: &OrchRuntime,
    project: String,
    approval_id: String,
    decision: &str,
    decided_by: String,
    rationale: Option<String>,
    json: bool,
) {
    let handler = DecideApprovalHandler::new(rt.approvals(), rt.clock());
    match handler
        .handle(DecideApprovalQuery {
            project_id: project,
            approval_id,
            decision: decision.into(),
            decided_by,
            rationale,
        })
        .await
    {
        Ok(out) => {
            if json {
                let dto = ApprovalDto::from(out.approval);
                println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
            } else {
                println!("{} {}", out.approval.status().as_str(), out.approval.id().as_str());
            }
        }
        Err(err) => fail(err),
    }
}

fn print_approvals(approvals: Vec<orch_domain::ApprovalRequest>, json: bool) {
    if json {
        let dtos: Vec<ApprovalDto> = approvals.into_iter().map(ApprovalDto::from).collect();
        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
    } else {
        for approval in approvals {
            println!(
                "{} card={} status={} scope={}",
                approval.id().as_str(),
                approval.card_id().as_str(),
                approval.status().as_str(),
                approval.scope().label()
            );
        }
    }
}

fn fail(err: PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
