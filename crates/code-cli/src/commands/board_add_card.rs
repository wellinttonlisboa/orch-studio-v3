use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use bootstrap::Runtime;
use contracts::board::CardDto;

use crate::texts::fail;

pub async fn run(runtime: &Runtime, project_id: String, title: String) {
    let handler = CreateCardHandler::new(
        runtime.projects(),
        runtime.boards(),
        runtime.card_spec_scaffolder(),
        runtime.clock(),
    );
    match handler
        .handle(CreateCardQuery {
            project_id,
            title,
            description: None,
            card_type: None,
            card_size: None,
            sprint_id: None,
            owner_handle: None,
        })
        .await
    {
        Ok(out) => {
            let dto = CardDto::from(out.card);
            println!("{}", serde_json::to_string_pretty(&dto).unwrap_or_default());
        }
        Err(err) => {
            fail(err);
        }
    }
}
