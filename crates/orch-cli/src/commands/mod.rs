pub mod agents_detect;
pub mod health;
pub mod serve;

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;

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
