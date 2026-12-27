use clap::Subcommand;

#[derive(Subcommand)]
pub enum WorktreesCommands {
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    Create {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        json: bool,
    },
    Remove {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        json: bool,
    },
}
