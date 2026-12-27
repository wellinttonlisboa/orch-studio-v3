use clap::Subcommand;

#[derive(Subcommand)]
pub enum BoardCommands {
    List { project_id: String },
    Add { project_id: String, title: String },
}
