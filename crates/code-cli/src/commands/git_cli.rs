use clap::Subcommand;

#[derive(Subcommand)]
pub enum GitCommands {
    /// Git status for a project.
    Status { project_id: String },
    /// Commit staged changes.
    Commit { project_id: String, message: String },
}
