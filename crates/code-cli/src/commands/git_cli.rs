use clap::Subcommand;

#[derive(Subcommand)]
pub enum GitCommands {
    Status { project_id: String },
    Commit { project_id: String, message: String },
}
