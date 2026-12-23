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
    /// Sync Orch rules into installed agent CLIs for a project.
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
