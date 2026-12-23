use clap::Subcommand;

#[derive(Subcommand)]
pub enum AgentsCommands {
    /// Detect installed CLIs.
    Detect,
}
