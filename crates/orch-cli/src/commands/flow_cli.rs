use clap::{Args, Subcommand};

#[derive(Args)]
pub struct FlowCliArgs {
    #[command(subcommand)]
    pub command: FlowCommands,
}

#[derive(Subcommand)]
pub enum FlowCommands {
    /// Evaluate guardrails for a project/card.
    Check {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
