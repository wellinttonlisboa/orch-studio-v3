use clap::Subcommand;

#[derive(Subcommand)]
pub enum DevicesCommands {
    Pair {
        #[arg(long)]
        json: bool,
    },
    List {
        #[arg(long)]
        json: bool,
    },
    Revoke {
        device_id: String,
        #[arg(long)]
        json: bool,
    },
}
