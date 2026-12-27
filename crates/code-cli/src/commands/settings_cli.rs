use clap::Subcommand;

#[derive(Subcommand)]
pub enum SettingsCommands {
    Show {
        #[arg(long)]
        json: bool,
    },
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
        json: bool,
    },
}
