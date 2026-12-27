use clap::Subcommand;

#[derive(Subcommand)]
pub enum AgentsCommands {
    Detect {
        #[arg(long)]
        json: bool,
    },
    Rescan {
        #[arg(long)]
        json: bool,
    },
    Hooks {
        #[command(subcommand)]
        command: AgentHooksCommands,
    },
    SyncRules {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum AgentHooksCommands {
    Status {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Install {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Remove {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
