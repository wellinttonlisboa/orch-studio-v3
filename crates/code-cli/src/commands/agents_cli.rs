use clap::Subcommand;

#[derive(Subcommand)]
pub enum AgentsCommands {
    /// List cached / freshly detected agent CLIs.
    Detect {
        /// Emit JSON matching the HTTP snapshot DTO.
        #[arg(long)]
        json: bool,
    },
    /// Force a new agent detection scan.
    Rescan {
        /// Emit JSON matching the HTTP snapshot DTO.
        #[arg(long)]
        json: bool,
    },
    /// Tier 3 native CLI hooks (HOOKS capability).
    Hooks {
        #[command(subcommand)]
        command: AgentHooksCommands,
    },
    /// Sync Code Studio rules into installed agent CLIs for a project.
    SyncRules {
        /// Registered project id.
        #[arg(long)]
        project: String,
        /// Limit sync to one agent kind slug.
        #[arg(long)]
        agent: Option<String>,
        /// Emit JSON matching the HTTP rule sync DTO.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum AgentHooksCommands {
    /// Show hook install status per agent.
    Status {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Install Code Studio hooks.
    Install {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Remove Code Studio hooks.
    Remove {
        #[arg(long)]
        project: String,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
