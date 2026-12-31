use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use application::worktree::use_cases::provision_card_worktree::ProvisionCardWorktreeQuery;
use bootstrap::Runtime;
use contracts::board::CardDto;

use crate::texts::fail;

pub async fn run(runtime: &Runtime, project_id: String, title: String) {
    let handler = CreateCardHandler::new(runtime.projects(), runtime.boards(), runtime.clock());
    match handler
        .handle(CreateCardQuery {
            project_id: project_id.clone(),
            title,
            description: None,
            card_size: None,
            sprint_id: None,
            owner_handle: None,
            label_ids: Vec::new(),
        })
        .await
    {
        Ok(out) => {
            if let Err(err) = runtime
                .provision_card_worktree()
                .handle(ProvisionCardWorktreeQuery {
                    project_id,
                    card_id: out.card.id().as_str().to_owned(),
                    base_branch_override: None,
                    override_reason: None,
                    force_materialize: false,
                })
                .await
            {
                fail(err);
            }
            let dto = CardDto::from(out.card);
            println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
        }
        Err(err) => {
            fail(err);
        }
    }
}
