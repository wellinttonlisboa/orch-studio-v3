use clap::Subcommand;

#[derive(Subcommand)]
pub enum BoardCommands {
    /// Print the board JSON.
    List { project_id: String },
    /// Create a card.
    Add { project_id: String, title: String },
    /// Move a card to another column.
    Move { project_id: String, card_id: String, status: String },
}
