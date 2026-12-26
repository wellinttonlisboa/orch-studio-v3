//! `orch` CLI entrypoint.

mod commands;

use clap::Parser;
use commands::{
    AgentsCommands, BoardCommands, Cli, Commands, GitCommands, ProjectsCommands, QualityCommands,
    SettingsCommands, SkillsCommands,
};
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
        Some(Commands::Settings { command }) => {
            let rt = commands::runtime().await;
            match command {
                SettingsCommands::Show { json } => {
                    commands::settings_commands::run_show(&rt, json).await;
                }
                SettingsCommands::Set {
                    theme,
                    language,
                    developer_name,
                    developer_email,
                    developer_handle,
                    global_agent_kind,
                    json,
                } => {
                    commands::settings_commands::run_set(
                        &rt,
                        commands::settings_commands::SettingsSetArgs {
                            theme,
                            language,
                            developer_name,
                            developer_email,
                            developer_handle,
                            global_agent_kind,
                            json,
                        },
                    )
                    .await;
                }
            }
        }
        Some(Commands::Skills { command }) => {
            let rt = commands::runtime().await;
            match command {
                SkillsCommands::List { project, json } => {
                    commands::skills_commands::run_list(&rt, project, json).await;
                }
                SkillsCommands::Show { project, slug, json } => {
                    commands::skills_commands::run_show(&rt, project, slug, json).await;
                }
                SkillsCommands::Save {
                    project,
                    slug,
                    name,
                    description,
                    body_file,
                    body,
                    tags,
                    json,
                } => {
                    commands::skills_commands::run_save(
                        &rt,
                        commands::skills_commands::SkillsSaveArgs {
                            project,
                            slug,
                            name,
                            description,
                            body_file,
                            body,
                            tags,
                            json,
                        },
                    )
                    .await;
                }
                SkillsCommands::Delete { project, slug } => {
                    commands::skills_commands::run_delete(&rt, project, slug).await;
                }
            }
        }
        Some(Commands::Quality { command }) => {
            let rt = commands::runtime().await;
            match command {
                QualityCommands::Summary { project, json } => {
                    commands::quality_commands::run_summary(&rt, project, json).await;
                }
                QualityCommands::List { project, json } => {
                    commands::quality_commands::run_list(&rt, project, json).await;
                }
                QualityCommands::Record {
                    project,
                    agent_kind,
                    input_tokens,
                    output_tokens,
                    cache_read_tokens,
                    cost_usd,
                    gate_verdict,
                    duration_ms,
                    card_id,
                    json,
                } => {
                    commands::quality_commands::run_record(
                        &rt,
                        commands::quality_commands::QualityRecordArgs {
                            project,
                            agent_kind,
                            input_tokens,
                            output_tokens,
                            cache_read_tokens,
                            cost_usd,
                            gate_verdict,
                            duration_ms,
                            card_id,
                            json,
                        },
                    )
                    .await;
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
        Some(Commands::Index { command }) => {
            let rt = commands::runtime().await;
            commands::index_commands::run(&rt, command).await;
        }
        Some(Commands::Search { query, project, json }) => {
            let rt = commands::runtime().await;
            commands::search_cli::run(&rt, query, project, json).await;
        }
        Some(Commands::Devices { command }) => {
            let rt = commands::runtime().await;
            commands::devices_commands::run(&rt, command).await;
        }
        Some(Commands::Notifications { command }) => {
            let rt = commands::runtime().await;
            commands::notifications_commands::run(&rt, command).await;
        }
        Some(Commands::Serve { bind, trusted_origins, token_stdin }) => {
            commands::serve::run(bind, trusted_origins, token_stdin).await?;
        }
    }

    Ok(())
}

#[expect(dead_code)]
const VERSION: &str = WORKSPACE_VERSION;
