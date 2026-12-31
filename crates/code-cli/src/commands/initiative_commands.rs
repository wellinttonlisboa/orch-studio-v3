//! `cs initiative` handlers.

use application::initiative::use_cases::{
    ApproveInitiativeContractHandler, CancelInitiativeHandler, CancelInitiativeQuery,
    CreateInitiativeHandler, CreateInitiativeQuery, ListInitiativesHandler,
    RequestInitiativeChangesHandler, RequestInitiativeChangesQuery, ShowInitiativeHandler,
    StopInitiativeHandler,
};
use bootstrap::Runtime;
use contracts::initiative::InitiativeDto;
use domain::Initiative;

use crate::texts::{fail, text};

pub async fn run_create(
    rt: &Runtime,
    workspace: String,
    projects: Vec<String>,
    prompt: String,
    title: String,
    provider: String,
    json: bool,
) {
    let handler = CreateInitiativeHandler::new(rt.initiative_studio());
    match handler
        .handle(CreateInitiativeQuery {
            title,
            workspace_id: workspace,
            project_ids: projects,
            prompt,
            provider_slug: provider,
        })
        .await
    {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

pub async fn run_list(rt: &Runtime, json: bool) {
    let handler = ListInitiativesHandler::new(rt.initiative_studio());
    match handler.handle().await {
        Ok(initiatives) => {
            if json {
                let dto: Vec<_> = initiatives.iter().map(InitiativeDto::from).collect();
                println!("{}", serde_json::to_string(&dto).unwrap_or_default());
            } else {
                for initiative in initiatives {
                    println!(
                        "{} {} {}",
                        initiative.id().as_str(),
                        initiative.status().as_str(),
                        initiative.title()
                    );
                }
            }
        }
        Err(error) => fail(error),
    }
}

pub async fn run_show(rt: &Runtime, id: String, json: bool) {
    let handler = ShowInitiativeHandler::new(rt.initiative_studio());
    match handler.handle(&id).await {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

pub async fn run_approve(rt: &Runtime, id: String, json: bool) {
    let handler = ApproveInitiativeContractHandler::new(rt.initiative_studio());
    match handler.handle(&id).await {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

pub async fn run_request_changes(rt: &Runtime, id: String, feedback: String, json: bool) {
    let handler = RequestInitiativeChangesHandler::new(rt.initiative_studio());
    match handler.handle(RequestInitiativeChangesQuery { id, feedback }).await {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

pub async fn run_stop(rt: &Runtime, id: String, json: bool) {
    let handler = StopInitiativeHandler::new(rt.initiative_studio());
    match handler.handle(&id).await {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

pub async fn run_cancel(rt: &Runtime, id: String, confirm: bool, json: bool) {
    let handler = CancelInitiativeHandler::new(rt.initiative_studio());
    match handler.handle(CancelInitiativeQuery { id, confirmed: confirm }).await {
        Ok(initiative) => print_initiative(&initiative, json),
        Err(error) => fail(error),
    }
}

fn print_initiative(initiative: &Initiative, json: bool) {
    if json {
        println!("{}", serde_json::to_string(&InitiativeDto::from(initiative)).unwrap_or_default());
    } else {
        println!("{}", text("initiative.saved", initiative.id().as_str()));
    }
}
