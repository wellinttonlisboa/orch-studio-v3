use clap::Subcommand;

#[derive(Subcommand)]
pub enum ApprovalsCommands {
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Approve {
        #[arg(long)]
        project: String,
        #[arg(long)]
        approval: String,
        #[arg(long, default_value = "code-cli")]
        by: String,
        #[arg(long)]
        rationale: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Deny {
        #[arg(long)]
        project: String,
        #[arg(long)]
        approval: String,
        #[arg(long, default_value = "code-cli")]
        by: String,
        #[arg(long)]
        rationale: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
