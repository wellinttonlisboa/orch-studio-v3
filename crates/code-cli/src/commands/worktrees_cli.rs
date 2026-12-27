use clap::Subcommand;

#[derive(Subcommand)]
pub enum WorktreesCommands {
    /// List card worktrees for a project.
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// Create a worktree for a card.
    Create {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: String,
        #[arg(long)]
        json: bool,
    },
    /// Remove a card worktree.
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
