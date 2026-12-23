use clap::Subcommand;

#[derive(Subcommand)]
pub enum ApprovalsCommands {
    /// List approval requests for a project (optional card filter).
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Approve a pending request.
    Approve {
        #[arg(long)]
        project: String,
        #[arg(long)]
        approval: String,
        #[arg(long, default_value = "orch-cli")]
        by: String,
        #[arg(long)]
        rationale: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Deny a pending request.
    Deny {
        #[arg(long)]
        project: String,
        #[arg(long)]
        approval: String,
        #[arg(long, default_value = "orch-cli")]
        by: String,
        #[arg(long)]
        rationale: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
