use clap::Subcommand;

#[derive(Subcommand)]
pub enum IndexCommands {
    /// Show workspace read-model status.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Rebuild the SQLite workspace index.
    Rebuild {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
