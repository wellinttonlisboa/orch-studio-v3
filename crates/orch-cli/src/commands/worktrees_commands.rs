use orch_application::shared::ports::PortError;
use orch_application::worktree::use_cases::create_card_worktree::{
    CreateCardWorktreeHandler, CreateCardWorktreeQuery,
};
use orch_application::worktree::use_cases::list_worktrees::{
    ListWorktreesHandler, ListWorktreesQuery,
};
use orch_application::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use orch_bootstrap::OrchRuntime;
use orch_contracts::worktree::CardWorktreeDto;

pub async fn run(rt: &OrchRuntime, command: super::WorktreesCommands) {
    match command {
        super::WorktreesCommands::List { project, json } => {
            let handler =
                ListWorktreesHandler::new(rt.projects(), rt.worktrees(), rt.worktree_git());
            match handler.handle(ListWorktreesQuery { project_id: project }).await {
                Ok(out) => {
                    if json {
                        let dtos: Vec<CardWorktreeDto> =
                            out.worktrees.into_iter().map(CardWorktreeDto::from).collect();
                        println!("{}", serde_json::to_string_pretty(&dtos).expect("json"));
                    } else {
                        for wt in out.worktrees {
                            println!(
                                "{} branch={} dirty={} path={}",
                                wt.card_id().as_str(),
                                wt.branch(),
                                wt.dirty(),
                                wt.path()
                            );
                        }
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::WorktreesCommands::Create { project, card, json } => {
            let handler = CreateCardWorktreeHandler::new(
                rt.projects(),
                rt.boards(),
                rt.worktrees(),
                rt.worktree_git(),
            );
            match handler
                .handle(CreateCardWorktreeQuery { project_id: project, card_id: card })
                .await
            {
                Ok(out) => {
                    if json {
                        let dto = CardWorktreeDto::from(out.worktree);
                        println!("{}", serde_json::to_string_pretty(&dto).expect("json"));
                    } else {
                        println!("{}", out.worktree.path());
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::WorktreesCommands::Remove { project, card, force, json: _ } => {
            let handler =
                RemoveCardWorktreeHandler::new(rt.projects(), rt.worktrees(), rt.worktree_git());
            match handler
                .handle(RemoveCardWorktreeQuery { project_id: project, card_id: card, force })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
    }
}

fn fail(err: PortError) -> ! {
    eprintln!("{err}");
    std::process::exit(1);
}
