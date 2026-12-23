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
}
