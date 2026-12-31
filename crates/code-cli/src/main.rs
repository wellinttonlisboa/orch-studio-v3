//! `cs` CLI entrypoint.

mod commands;
mod help;
mod texts;

use application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use commands::{
    AgentsCommands, BoardCommands, CardCommands, CardGitCommands, CardWorktreeCommands, Commands,
    GitCommands, InitiativeCommands, ProjectsCommands, QualityCommands, RegistryCommands,
    SettingsCommands, SkillsCommands, WorkspaceCommands,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let cli = help::parse();

    match cli.command {
        None | Some(Commands::Health) => commands::health::run(&commands::runtime().await),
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
            AgentsCommands::Detect { json } => {
                commands::agents_detect::run(&commands::runtime().await, json).await;
            }
            AgentsCommands::Rescan { json } => {
                commands::agents_rescan::run(&commands::runtime().await, json).await;
            }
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
                let rt = commands::runtime().await;
                commands::agents_sync_rules::run(&rt, project, agent, json).await;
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
            }
        }
        Some(Commands::Card { command }) => {
            let rt = commands::runtime().await;
            match command {
                CardCommands::Worktree { command } => match command {
                    CardWorktreeCommands::Status { .. }
                    | CardWorktreeCommands::Create { .. }
                    | CardWorktreeCommands::Remove { .. } => {
                        commands::card_worktree_commands::run(&rt, command).await;
                    }
                },
                CardCommands::Git { command } => match command {
                    CardGitCommands::Status { .. }
                    | CardGitCommands::Stage { .. }
                    | CardGitCommands::Unstage { .. }
                    | CardGitCommands::Discard { .. }
                    | CardGitCommands::Commit { .. }
                    | CardGitCommands::Push { .. }
                    | CardGitCommands::Pull { .. }
                    | CardGitCommands::Sync { .. }
                    | CardGitCommands::Pr { .. } => {
                        commands::card_git_commands::run(&rt, command).await;
                    }
                },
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
        Some(Commands::Registry { command }) => {
            let rt = commands::runtime().await;
            match command {
                RegistryCommands::Add { url, git_ref, layer, name, project, json } => {
                    commands::registry_commands::run_add(
                        &rt, url, git_ref, layer, name, project, json,
                    )
                    .await;
                }
                RegistryCommands::List { json } => {
                    commands::registry_commands::run_list(&rt, json).await;
                }
                RegistryCommands::Sync { project, apply, approve, keep_pinned, json } => {
                    commands::registry_commands::run_sync(
                        &rt,
                        commands::registry_commands::RegistrySyncRequest {
                            project,
                            apply,
                            approve,
                            keep_pinned,
                            json,
                        },
                    )
                    .await;
                }
                RegistryCommands::Pin { project, kind, slug } => {
                    commands::registry_commands::run_pin(&rt, project, kind, slug).await;
                }
                RegistryCommands::Override { project, kind, slug, body } => {
                    commands::registry_commands::run_override(&rt, project, kind, slug, body).await;
                }
                RegistryCommands::Trust { project, hash } => {
                    commands::registry_commands::run_trust(&rt, project, hash).await;
                }
                RegistryCommands::Materialize { project } => {
                    commands::registry_commands::run_materialize(&rt, project).await;
                }
            }
        }
        Some(Commands::Workspace { command }) => {
            let rt = commands::runtime().await;
            match command {
                WorkspaceCommands::Create { name, id, projects, json } => {
                    commands::workspace_commands::run_create(&rt, name, id, projects, json).await;
                }
                WorkspaceCommands::List { json } => {
                    commands::workspace_commands::run_list(&rt, json).await;
                }
                WorkspaceCommands::Show { id, json } => {
                    commands::workspace_commands::run_show(&rt, id, json).await;
                }
                WorkspaceCommands::Update { id, name, projects, json } => {
                    commands::workspace_commands::run_update(&rt, id, name, projects, json).await;
                }
            }
        }
        Some(Commands::Initiative { command }) => {
            let rt = commands::runtime().await;
            match command {
                InitiativeCommands::Create {
                    workspace,
                    projects,
                    prompt,
                    title,
                    provider,
                    json,
                } => {
                    commands::initiative_commands::run_create(
                        &rt, workspace, projects, prompt, title, provider, json,
                    )
                    .await;
                }
                InitiativeCommands::List { json } => {
                    commands::initiative_commands::run_list(&rt, json).await;
                }
                InitiativeCommands::Show { id, json } => {
                    commands::initiative_commands::run_show(&rt, id, json).await;
                }
                InitiativeCommands::ApproveContract { id, json } => {
                    commands::initiative_commands::run_approve(&rt, id, json).await;
                }
                InitiativeCommands::RequestChanges { id, feedback, json } => {
                    commands::initiative_commands::run_request_changes(&rt, id, feedback, json)
                        .await;
                }
                InitiativeCommands::Stop { id, json } => {
                    commands::initiative_commands::run_stop(&rt, id, json).await;
                }
                InitiativeCommands::Cancel { id, confirm, json } => {
                    commands::initiative_commands::run_cancel(&rt, id, confirm, json).await;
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
            let served = commands::serve::run(bind, trusted_origins, token_stdin).await;
            served.unwrap_or_else(|err| texts::fail(err));
        }
    }
}

#[expect(dead_code)]
const VERSION: &str = WORKSPACE_VERSION;
