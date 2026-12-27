use clap::Subcommand;

#[derive(Subcommand)]
pub enum NotificationsCommands {
    /// List attention feed items.
    Attention {
        #[arg(long)]
        json: bool,
    },
}
