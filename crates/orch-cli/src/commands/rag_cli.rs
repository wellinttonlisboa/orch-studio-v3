use clap::Subcommand;

#[derive(Subcommand)]
pub enum RagCommands {
    /// Show RAG config and index status.
    Status {
        /// Registered project id.
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Enable RAG for a project.
    Enable {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Disable RAG for a project.
    Disable {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Rebuild the RAG index.
    Reindex {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    /// Search the RAG index.
    Search {
        project_id: String,
        /// Query text.
        query: String,
        #[arg(long, default_value_t = 10)]
        limit: u32,
        #[arg(long)]
        json: bool,
    },
}
