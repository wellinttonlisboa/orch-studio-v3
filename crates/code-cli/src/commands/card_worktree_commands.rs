use application::worktree::use_cases::get_card_worktree_status::GetCardWorktreeStatusQuery;
use application::worktree::use_cases::provision_card_worktree::ProvisionCardWorktreeQuery;
use application::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use bootstrap::Runtime;
use contracts::worktree::{CardWorktreeSpecDto, CardWorktreeStatusDto};

use crate::texts::fail;

/// Runs `cs card worktree`.
pub async fn run(rt: &Runtime, command: super::CardWorktreeCommands) {
    match command {
        super::CardWorktreeCommands::Status { project, card, json } => {
            match rt
                .card_worktree_status()
                .handle(GetCardWorktreeStatusQuery { project_id: project, card_id: card })
                .await
            {
                Ok(out) => {
                    let dto = CardWorktreeStatusDto::from(out.status);
                    if json {
                        match serde_json::to_string_pretty(&dto) {
                            Ok(text) => println!("{text}"),
                            Err(err) => fail(err),
                        }
                    } else if dto.exists {
                        let branch = dto.branch.unwrap_or_default();
                        let path = dto.path.unwrap_or_default();
                        println!(
                            "{} branch={} dirty={} +{} -{} path={}",
                            dto.human_id, branch, dto.dirty, dto.additions, dto.deletions, path
                        );
                    } else {
                        println!("{} missing", dto.human_id);
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::CardWorktreeCommands::Create { project, card, json } => {
            match rt
                .provision_card_worktree()
                .handle(ProvisionCardWorktreeQuery {
                    project_id: project,
                    card_id: card,
                    base_branch_override: None,
                    override_reason: None,
                    force_materialize: true,
                })
                .await
            {
                Ok(out) => {
                    let dto = CardWorktreeSpecDto::from(out.spec);
                    if json {
                        match serde_json::to_string_pretty(&dto) {
                            Ok(text) => println!("{text}"),
                            Err(err) => fail(err),
                        }
                    } else {
                        println!("{}", dto.worktree_path);
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::CardWorktreeCommands::Remove { project, card, force, json: _ } => {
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
