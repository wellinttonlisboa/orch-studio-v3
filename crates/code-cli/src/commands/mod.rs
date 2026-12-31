pub mod agents_cli;
pub mod agents_detect;
pub mod agents_hooks;
pub mod agents_rescan;
pub mod agents_sync_rules;
pub mod analyze_cli;
pub mod approvals_cli;
pub mod approvals_commands;
pub mod board_add_card;
pub mod board_cli;
pub mod board_get;
pub mod card_cli;
pub mod card_git_commands;
pub mod card_worktree_commands;
pub mod devices_cli;
pub mod devices_commands;
pub mod doctor_cli;
pub mod flow_check;
pub mod flow_cli;
pub mod git_cli;
pub mod git_commit;
pub mod git_status;
pub mod health;
pub mod index_cli;
pub mod index_commands;
pub mod init_cli;
pub mod initiative_cli;
pub mod initiative_commands;
pub mod knowledge_cli;
pub mod knowledge_commands;
pub mod mcp_cli;
pub mod mcp_commands;
pub mod mcp_serve;
pub mod notifications_cli;
pub mod notifications_commands;
pub mod projects_add;
pub mod projects_cli;
pub mod projects_list;
pub mod projects_remove;
pub mod quality_cli;
pub mod quality_commands;
pub mod questions_cli;
pub mod questions_commands;
pub mod registry_cli;
pub mod registry_commands;
pub mod search_cli;
pub mod serve;
pub mod settings_cli;
pub mod settings_commands;
pub mod skills_cli;
pub mod skills_commands;
pub mod sprint_cli;
pub mod sprint_commands;
pub mod workspace_cli;
pub mod workspace_commands;
pub mod worktrees_cli;
pub mod worktrees_commands;

use std::net::SocketAddr;

use application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use bootstrap::Runtime;
use clap::{Parser, Subcommand};
use domain::TrustedOrigin;

pub use self::agents_cli::{AgentHooksCommands, AgentsCommands};
pub use self::approvals_cli::ApprovalsCommands;
pub use self::board_cli::BoardCommands;
pub use self::card_cli::{CardCommands, CardGitCommands, CardWorktreeCommands};
pub use self::devices_cli::DevicesCommands;
pub use self::flow_cli::{FlowCliArgs, FlowCommands};
pub use self::git_cli::GitCommands;
pub use self::index_cli::IndexCommands;
pub use self::initiative_cli::InitiativeCommands;
pub use self::knowledge_cli::KnowledgeCommands;
pub use self::mcp_cli::McpCommands;
pub use self::notifications_cli::NotificationsCommands;
pub use self::projects_cli::ProjectsCommands;
pub use self::quality_cli::QualityCommands;
pub use self::questions_cli::QuestionsCommands;
pub use self::registry_cli::RegistryCommands;
pub use self::settings_cli::SettingsCommands;
pub use self::skills_cli::SkillsCommands;
pub use self::sprint_cli::SprintCommands;
pub use self::workspace_cli::WorkspaceCommands;
pub use self::worktrees_cli::WorktreesCommands;

#[derive(Parser)]
#[command(name = "cs", version = WORKSPACE_VERSION)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    Health,
    Doctor {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Analyze {
        path: String,
        #[arg(long)]
        json: bool,
    },
    Init {
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        git: bool,
        #[arg(long)]
        json: bool,
    },
    Agents {
        #[command(subcommand)]
        command: AgentsCommands,
    },
    Projects {
        #[command(subcommand)]
        command: ProjectsCommands,
    },
    Settings {
        #[command(subcommand)]
        command: SettingsCommands,
    },
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    Registry {
        #[command(subcommand)]
        command: RegistryCommands,
    },
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommands,
    },
    Initiative {
        #[command(subcommand)]
        command: InitiativeCommands,
    },
    Quality {
        #[command(subcommand)]
        command: QualityCommands,
    },
    Board {
        #[command(subcommand)]
        command: BoardCommands,
    },
    Card {
        #[command(subcommand)]
        command: CardCommands,
    },
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    Sprint {
        #[command(subcommand)]
        command: SprintCommands,
    },
    Knowledge {
        #[command(subcommand)]
        command: Box<KnowledgeCommands>,
    },
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    Flow {
        #[command(flatten)]
        args: FlowCliArgs,
    },
    Approvals {
        #[command(subcommand)]
        command: ApprovalsCommands,
    },
    Questions {
        #[command(subcommand)]
        command: QuestionsCommands,
    },
    Worktrees {
        #[command(subcommand)]
        command: WorktreesCommands,
    },
    Index {
        #[command(subcommand)]
        command: IndexCommands,
    },
    Search {
        query: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Devices {
        #[command(subcommand)]
        command: DevicesCommands,
    },
    Notifications {
        #[command(subcommand)]
        command: NotificationsCommands,
    },
    Serve {
        #[arg(long, default_value = "127.0.0.1:9470")]
        bind: SocketAddr,
        #[arg(long = "allow-origin", value_name = "ORIGIN", value_parser = TrustedOrigin::parse)]
        trusted_origins: Vec<TrustedOrigin>,
        #[arg(long)]
        token_stdin: bool,
    },
}

/// Runtime of a command, which speaks the language chosen in the app from here on.
pub async fn runtime() -> Runtime {
    let runtime = Runtime::bootstrap().await.unwrap_or_else(|err| crate::texts::fail(err));
    crate::texts::follow_settings(&runtime).await;
    runtime
}
