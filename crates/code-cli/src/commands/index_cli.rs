use clap::Subcommand;

#[derive(Subcommand)]
pub enum IndexCommands {
    Status {
        #[arg(long)]
        json: bool,
    },
    Rebuild {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
