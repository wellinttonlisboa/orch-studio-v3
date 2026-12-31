use clap::Subcommand;

/// `cs card`.
#[derive(Subcommand)]
pub enum CardCommands {
    /// Worktree of a card.
    Worktree {
        #[command(subcommand)]
        command: CardWorktreeCommands,
    },
}

/// `cs card worktree`.
#[derive(Subcommand)]
pub enum CardWorktreeCommands {
    /// Status of the folder of a card.
    Status {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        json: bool,
    },
    /// Create the folder of a card.
    Create {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove the folder of a card.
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
