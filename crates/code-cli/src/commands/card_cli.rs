use clap::Subcommand;

/// `cs card`.
#[derive(Subcommand)]
pub enum CardCommands {
    /// Worktree of a card.
    Worktree {
        #[command(subcommand)]
        command: CardWorktreeCommands,
    },
    /// Git of a card worktree.
    Git {
        #[command(subcommand)]
        command: CardGitCommands,
    },
}

/// `cs card git`.
#[derive(Subcommand)]
pub enum CardGitCommands {
    /// Status of the card worktree.
    Status {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        json: bool,
    },
    /// Stage paths, or every change when none are given.
    Stage {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        paths: Vec<String>,
    },
    /// Unstage paths, or every staged path when none are given.
    Unstage {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        paths: Vec<String>,
    },
    /// Discard working-tree changes. Needs `--confirm`.
    Discard {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        confirm: bool,
        paths: Vec<String>,
    },
    /// Commit staged files.
    Commit {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        message: String,
    },
    /// Push the card branch. Force needs `--confirm-force`.
    Push {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        confirm_force: bool,
    },
    /// Pull with rebase.
    Pull {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
    },
    /// Fetch and rebase onto the base.
    Sync {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
    },
    /// Open the pull request of the card.
    Pr {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        draft: bool,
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
