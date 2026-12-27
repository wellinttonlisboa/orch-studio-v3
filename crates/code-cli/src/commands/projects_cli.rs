use clap::Subcommand;

#[derive(Subcommand)]
pub enum ProjectsCommands {
    /// List registered projects.
    List,
    /// Register a workspace directory.
    Add {
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        id: Option<String>,
    },
    /// Remove a registered project.
    Remove { id: String },
}
