use application::card_git::use_cases::commit_card_git::CommitCardGitCommand;
use application::card_git::use_cases::discard_card_git_files::DiscardCardGitFilesCommand;
use application::card_git::use_cases::get_card_git_status::GetCardGitStatusQuery;
use application::card_git::use_cases::open_card_git_pr::OpenCardGitPrCommand;
use application::card_git::use_cases::pull_card_git::PullCardGitCommand;
use application::card_git::use_cases::push_card_git::PushCardGitCommand;
use application::card_git::use_cases::stage_card_git_files::StageCardGitFilesCommand;
use application::card_git::use_cases::sync_card_git::SyncCardGitCommand;
use application::card_git::use_cases::unstage_card_git_files::UnstageCardGitFilesCommand;
use bootstrap::Runtime;
use contracts::card_git::CardGitStatusDto;

use crate::texts::fail;

/// Runs `cs card git`.
pub async fn run(rt: &Runtime, command: super::CardGitCommands) {
    match command {
        super::CardGitCommands::Status { project, card, json } => {
            match rt
                .get_card_git_status()
                .handle(GetCardGitStatusQuery { project_id: project, card_id: card })
                .await
            {
                Ok(out) => {
                    let dto = CardGitStatusDto::from(out.status);
                    if json {
                        match serde_json::to_string_pretty(&dto) {
                            Ok(text) => println!("{text}"),
                            Err(err) => fail(err),
                        }
                    } else {
                        println!(
                            "{} {} ahead={} behind={} +{} -{} files={}",
                            dto.human_id,
                            dto.branch,
                            dto.ahead,
                            dto.behind,
                            dto.additions,
                            dto.deletions,
                            dto.files.len()
                        );
                    }
                }
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Stage { project, card, paths } => {
            match rt
                .stage_card_git_files()
                .handle(StageCardGitFilesCommand { project_id: project, card_id: card, paths })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Unstage { project, card, paths } => {
            match rt
                .unstage_card_git_files()
                .handle(UnstageCardGitFilesCommand { project_id: project, card_id: card, paths })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Discard { project, card, paths, confirm } => {
            match rt
                .discard_card_git_files()
                .handle(DiscardCardGitFilesCommand {
                    project_id: project,
                    card_id: card,
                    paths,
                    confirm,
                })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Commit { project, card, message } => {
            match rt
                .commit_card_git()
                .handle(CommitCardGitCommand { project_id: project, card_id: card, message })
                .await
            {
                Ok(out) => println!("{}", out.sha),
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Push { project, card, force, confirm_force } => {
            match rt
                .push_card_git()
                .handle(PushCardGitCommand {
                    project_id: project,
                    card_id: card,
                    force,
                    confirm_force,
                })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Pull { project, card } => {
            match rt
                .pull_card_git()
                .handle(PullCardGitCommand { project_id: project, card_id: card })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Sync { project, card } => {
            match rt
                .sync_card_git()
                .handle(SyncCardGitCommand { project_id: project, card_id: card })
                .await
            {
                Ok(()) => {}
                Err(err) => fail(err),
            }
        }
        super::CardGitCommands::Pr { project, card, title, description, draft } => {
            match rt
                .open_card_git_pr()
                .handle(OpenCardGitPrCommand {
                    project_id: project,
                    card_id: card,
                    title,
                    description,
                    draft,
                })
                .await
            {
                Ok(out) => println!("{}", out.number),
                Err(err) => fail(err),
            }
        }
    }
}
