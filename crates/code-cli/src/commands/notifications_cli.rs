use clap::Subcommand;

#[derive(Subcommand)]
pub enum NotificationsCommands {
    Attention {
        #[arg(long)]
        json: bool,
    },
}
