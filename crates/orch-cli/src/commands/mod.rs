pub mod agents_cli;
pub mod agents_detect;
pub mod board_add_card;
pub mod board_cli;
pub mod board_get;
pub mod board_move_card;
pub mod git_cli;
pub mod git_commit;
pub mod git_status;
pub mod health;
pub mod projects_add;
pub mod projects_cli;
pub mod projects_list;
pub mod projects_remove;
pub mod serve;

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use orch_bootstrap::OrchRuntime;

pub use self::agents_cli::AgentsCommands;
pub use self::board_cli::BoardCommands;
pub use self::git_cli::GitCommands;
pub use self::projects_cli::ProjectsCommands;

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

pub async fn runtime() -> OrchRuntime {
    OrchRuntime::bootstrap().await.unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    })
}
