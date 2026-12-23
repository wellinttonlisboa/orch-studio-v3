//! `orch` — Orch Studio v3 CLI.

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::use_cases::{APPLICATION_VERSION, DetectInstalledAgents, GetSystemHealth};
use orch_infrastructure::OrchRuntime;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "orch", version = APPLICATION_VERSION, about = "Orch Studio v3")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Print backend health as JSON.
    Health,
    /// Agent discovery commands.
    Agents {
        #[command(subcommand)]
        command: AgentsCommands,
    },
    /// Start the HTTP API server.
    Serve {
        /// Listen address (default 127.0.0.1:9470).
        #[arg(long, default_value = "127.0.0.1:9470")]
        bind: SocketAddr,
    },
}

#[derive(Subcommand)]
enum AgentsCommands {
    /// Detect installed agent CLIs on this machine.
    Detect,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let cli = Cli::parse();

    match cli.command {
        None | Some(Commands::Health) => {
            let health = GetSystemHealth::execute();
            println!("{}", serde_json::to_string_pretty(&health)?);
        }
        Some(Commands::Agents { command: AgentsCommands::Detect }) => {
            let runtime = OrchRuntime::bootstrap().await?;
            let uc = DetectInstalledAgents::new(runtime.agents.as_ref());
            let agents = uc.execute().await?;
            println!("{}", serde_json::to_string_pretty(&agents)?);
        }
        Some(Commands::Serve { bind }) => {
            orch_server::serve(bind).await?;
        }
    }

    Ok(())
}
