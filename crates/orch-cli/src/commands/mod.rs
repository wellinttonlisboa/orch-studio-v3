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
pub mod rag_cli;
pub mod rag_commands;
pub mod search_cli;
pub mod serve;
pub mod settings_cli;
pub mod settings_commands;
pub mod skills_cli;
pub mod skills_commands;
pub mod sprint_cli;
pub mod sprint_commands;
pub mod worktrees_cli;
pub mod worktrees_commands;

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use orch_bootstrap::OrchRuntime;
use orch_domain::TrustedOrigin;

pub use self::agents_cli::{AgentHooksCommands, AgentsCommands};
pub use self::approvals_cli::ApprovalsCommands;
pub use self::board_cli::BoardCommands;
pub use self::devices_cli::DevicesCommands;
pub use self::flow_cli::{FlowCliArgs, FlowCommands};
pub use self::git_cli::GitCommands;
pub use self::index_cli::IndexCommands;
pub use self::knowledge_cli::KnowledgeCommands;
pub use self::mcp_cli::McpCommands;
pub use self::notifications_cli::NotificationsCommands;
pub use self::projects_cli::ProjectsCommands;
pub use self::quality_cli::QualityCommands;
pub use self::questions_cli::QuestionsCommands;
pub use self::rag_cli::RagCommands;
pub use self::settings_cli::SettingsCommands;
pub use self::skills_cli::SkillsCommands;
pub use self::sprint_cli::SprintCommands;
pub use self::worktrees_cli::WorktreesCommands;

#[derive(Parser)]
#[command(name = "orch", version = WORKSPACE_VERSION, about = "Orch Studio v3")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Print backend health JSON.
    Health,
    /// Environment and project diagnostics.
    Doctor {
        /// Registered project id for scoped checks.
        #[arg(long)]
        project: Option<String>,
        /// Emit JSON only.
        #[arg(long)]
        json: bool,
    },
    /// Analyze a workspace directory without registering.
    Analyze {
        /// Workspace root path.
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Initialize Orch files and register the project.
    Init {
        /// Workspace root path.
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        git: bool,
        #[arg(long)]
        json: bool,
    },
    /// Agent commands.
    Agents {
        #[command(subcommand)]
        command: AgentsCommands,
    },
    /// Registered projects.
    Projects {
        #[command(subcommand)]
        command: ProjectsCommands,
    },
    /// App and developer settings.
    Settings {
        #[command(subcommand)]
        command: SettingsCommands,
    },
    /// Project skills catalog.
    Skills {
        #[command(subcommand)]
        command: SkillsCommands,
    },
    /// Quality and cost metrics.
    Quality {
        #[command(subcommand)]
        command: QualityCommands,
    },
    /// Kanban board.
    Board {
        #[command(subcommand)]
        command: BoardCommands,
    },
    /// Git operations for a project workspace.
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    /// Sprint planning.
    Sprint {
        #[command(subcommand)]
        command: SprintCommands,
    },
    /// Project knowledge (ADR, rules, memories).
    Knowledge {
        #[command(subcommand)]
        command: Box<KnowledgeCommands>,
    },
    /// Retrieval-augmented generation.
    Rag {
        #[command(subcommand)]
        command: RagCommands,
    },
    /// Model Context Protocol servers.
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    /// Flow guardrail checks.
    Flow {
        #[command(flatten)]
        args: FlowCliArgs,
    },
    /// Approval grants for cards.
    Approvals {
        #[command(subcommand)]
        command: ApprovalsCommands,
    },
    /// Agent questions on cards.
    Questions {
        #[command(subcommand)]
        command: QuestionsCommands,
    },
    /// Per-card git worktrees.
    Worktrees {
        #[command(subcommand)]
        command: WorktreesCommands,
    },
    /// Workspace SQLite read model.
    Index {
        #[command(subcommand)]
        command: IndexCommands,
    },
    /// Fast workspace search.
    Search {
        query: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Paired devices and pairing codes.
    Devices {
        #[command(subcommand)]
        command: DevicesCommands,
    },
    /// Attention feed and push subscriptions.
    Notifications {
        #[command(subcommand)]
        command: NotificationsCommands,
    },
    /// Start HTTP API.
    Serve {
        /// Listen address.
        #[arg(long, default_value = "127.0.0.1:9470")]
        bind: SocketAddr,
        /// Browser origin allowed to call the API (repeatable; `null` for pages loaded from a file).
        #[arg(long = "allow-origin", value_name = "ORIGIN", value_parser = TrustedOrigin::parse)]
        trusted_origins: Vec<TrustedOrigin>,
        /// Read the session token from standard input instead of generating and printing one.
        #[arg(long)]
        token_stdin: bool,
    },
}

/// Runtime of a command, which speaks the language chosen in the app from here on.
pub async fn runtime() -> OrchRuntime {
    let runtime = OrchRuntime::bootstrap().await.unwrap_or_else(|err| crate::texts::fail(err));
    crate::texts::follow_settings(&runtime).await;
    runtime
}
