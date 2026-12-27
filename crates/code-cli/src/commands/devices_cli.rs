use clap::Subcommand;

#[derive(Subcommand)]
pub enum DevicesCommands {
    /// Create a pairing code.
    Pair {
        #[arg(long)]
        json: bool,
    },
    /// List paired devices.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Revoke a device.
    Revoke {
        device_id: String,
        #[arg(long)]
        json: bool,
    },
}
