use clap::Subcommand;

#[derive(Subcommand)]
pub enum SettingsCommands {
    /// Show app settings as JSON or text.
    Show {
        #[arg(long)]
        json: bool,
    },
    /// Update one or more app settings fields.
    Set {
        #[arg(long)]
        theme: Option<String>,
        #[arg(long)]
        language: Option<String>,
        #[arg(long)]
        developer_name: Option<String>,
        #[arg(long)]
        developer_email: Option<String>,
        #[arg(long)]
        developer_handle: Option<String>,
        #[arg(long)]
        global_agent_kind: Option<String>,
        #[arg(long)]
        json: bool,
    },
}
