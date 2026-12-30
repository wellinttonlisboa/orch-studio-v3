use clap::Subcommand;

#[derive(Subcommand)]
pub enum InitiativeCommands {
    Create {
        #[arg(long)]
        workspace: String,
        #[arg(long = "project")]
        projects: Vec<String>,
        #[arg(long)]
        prompt: String,
        #[arg(long, default_value = "")]
        title: String,
        #[arg(long, default_value = "claude_code")]
        provider: String,
        #[arg(long)]
        json: bool,
    },
    List {
        #[arg(long)]
        json: bool,
    },
    Show {
        id: String,
        #[arg(long)]
        json: bool,
    },
    ApproveContract {
        id: String,
        #[arg(long)]
        json: bool,
    },
    RequestChanges {
        id: String,
        #[arg(long)]
        feedback: String,
        #[arg(long)]
        json: bool,
    },
    Stop {
        id: String,
        #[arg(long)]
        json: bool,
    },
    Cancel {
        id: String,
        #[arg(long)]
        confirm: bool,
        #[arg(long)]
        json: bool,
    },
}
