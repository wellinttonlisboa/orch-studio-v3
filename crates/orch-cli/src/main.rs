//! `orch` CLI entrypoint.

mod commands;

use std::sync::Arc;

use clap::Parser;
use commands::{AgentsCommands, Cli, Commands};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use orch_bootstrap::build_runtime;
use orch_server::serve;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let cli = Cli::parse();

    match cli.command {
        None | Some(Commands::Health) => commands::health::run().await?,
        Some(Commands::Agents { command }) => match command {
            AgentsCommands::Detect => commands::agents_detect::run().await?,
        },
        Some(Commands::Serve { bind }) => {
            let runtime = Arc::new(build_runtime().await?);
            serve(bind, runtime).await?;
        }
    }

    Ok(())
}

#[expect(dead_code)]
const VERSION: &str = WORKSPACE_VERSION;
