//! `orch` CLI entrypoint.

mod commands;

use clap::Parser;
use commands::{AgentsCommands, BoardCommands, Cli, Commands, GitCommands, ProjectsCommands};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    match cli.command {
        None | Some(Commands::Health) => commands::health::run().await?,
        Some(Commands::Doctor { project, json }) => {
            let rt = commands::runtime().await;
            commands::doctor_cli::run(&rt, project, json).await;
        }
        Some(Commands::Analyze { path, json }) => {
            let rt = commands::runtime().await;
            commands::analyze_cli::run(&rt, path, json).await;
        }
        Some(Commands::Init { path, name, git, json }) => {
            let rt = commands::runtime().await;
            commands::init_cli::run(&rt, path, name, git, json).await;
        }
        Some(Commands::Agents { command }) => match command {
            AgentsCommands::Detect { json } => commands::agents_detect::run(json).await?,
            AgentsCommands::Rescan { json } => commands::agents_rescan::run(json).await?,
            AgentsCommands::Hooks { command } => {
                let rt = commands::runtime().await;
                match command {
                    commands::AgentHooksCommands::Status { project, agent, json } => {
                        commands::agents_hooks::run_status(&rt, project, agent, json).await;
                    }
                    commands::AgentHooksCommands::Install { project, agent, json } => {
                        commands::agents_hooks::run_install(&rt, project, agent, json).await;
                    }
                    commands::AgentHooksCommands::Remove { project, agent, json } => {
                        commands::agents_hooks::run_remove(&rt, project, agent, json).await;
                    }
                }
            }
            AgentsCommands::SyncRules { project, agent, json } => {
                commands::agents_sync_rules::run(project, agent, json).await?;
            }
        },
        Some(Commands::Projects { command }) => {
            let rt = commands::runtime().await;
            match command {
                ProjectsCommands::List => {
                    commands::projects_list::run(&rt).await;
                }
                ProjectsCommands::Add { path, name, id } => {
                    commands::projects_add::run(&rt, path, name, id).await;
                }
                ProjectsCommands::Remove { id } => {
                    commands::projects_remove::run(&rt, id).await;
                }
            }
        }
        Some(Commands::Board { command }) => {
            let rt = commands::runtime().await;
            match command {
                BoardCommands::List { project_id } => {
                    commands::board_get::run(&rt, project_id).await;
                }
                BoardCommands::Add { project_id, title } => {
                    commands::board_add_card::run(&rt, project_id, title).await;
                }
                BoardCommands::Move { project_id, card_id, status } => {
                    commands::board_move_card::run(&rt, project_id, card_id, status).await;
                }
            }
        }
        Some(Commands::Git { command }) => {
            let rt = commands::runtime().await;
            match command {
                GitCommands::Status { project_id } => {
                    commands::git_status::run(&rt, project_id).await;
                }
                GitCommands::Commit { project_id, message } => {
                    commands::git_commit::run(&rt, project_id, message).await;
                }
            }
        }
        Some(Commands::Sprint { command }) => {
            let rt = commands::runtime().await;
            commands::sprint_commands::run(&rt, command).await;
        }
        Some(Commands::Knowledge { command }) => {
            let rt = commands::runtime().await;
            commands::knowledge_commands::run(&rt, *command).await;
        }
        Some(Commands::Rag { command }) => {
            let rt = commands::runtime().await;
            commands::rag_commands::run(&rt, command).await;
        }
        Some(Commands::Mcp { command }) => {
            let rt = commands::runtime().await;
            commands::mcp_commands::run(&rt, command).await;
        }
        Some(Commands::Flow { args }) => {
            let rt = commands::runtime().await;
            match args.command {
                commands::FlowCommands::Check { project, card, json } => {
                    commands::flow_check::run(&rt, project, card, json).await;
                }
            }
        }
        Some(Commands::Approvals { command }) => {
            let rt = commands::runtime().await;
            commands::approvals_commands::run(&rt, command).await;
        }
        Some(Commands::Questions { command }) => {
            let rt = commands::runtime().await;
            commands::questions_commands::run(&rt, command).await;
        }
        Some(Commands::Worktrees { command }) => {
            let rt = commands::runtime().await;
            commands::worktrees_commands::run(&rt, command).await;
        }
        Some(Commands::Serve { bind }) => commands::serve::run(bind).await?,
    }

    Ok(())
}

#[expect(dead_code)]
const VERSION: &str = WORKSPACE_VERSION;
