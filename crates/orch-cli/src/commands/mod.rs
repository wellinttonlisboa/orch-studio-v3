pub mod agents_detect;
pub mod board_add_card;
pub mod board_get;
pub mod board_move_card;
pub mod git_commit;
pub mod git_status;
pub mod health;
pub mod projects_add;
pub mod projects_list;
pub mod projects_remove;
pub mod serve;

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use orch_bootstrap::OrchRuntime;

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
    /// Start HTTP API.
    Serve {
        /// Listen address.
        #[arg(long, default_value = "127.0.0.1:9470")]
        bind: SocketAddr,
    },
}

#[derive(Subcommand)]
pub enum AgentsCommands {
    /// Detect installed CLIs.
    Detect,
}

#[derive(Subcommand)]
pub enum ProjectsCommands {
    /// List registered projects.
    List,
    /// Register a workspace directory.
    Add {
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        id: Option<String>,
    },
    /// Remove a registered project.
    Remove { id: String },
}

#[derive(Subcommand)]
pub enum BoardCommands {
    /// Print the board JSON.
    List { project_id: String },
    /// Create a card.
    Add { project_id: String, title: String },
    /// Move a card to another column.
    Move { project_id: String, card_id: String, status: String },
}

#[derive(Subcommand)]
pub enum GitCommands {
    /// Git status for a project.
    Status { project_id: String },
    /// Commit staged changes.
    Commit { project_id: String, message: String },
}

pub async fn runtime() -> OrchRuntime {
    OrchRuntime::bootstrap().await.unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    })
}
