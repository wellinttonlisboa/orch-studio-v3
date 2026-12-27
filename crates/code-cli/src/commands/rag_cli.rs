use clap::Subcommand;

#[derive(Subcommand)]
pub enum RagCommands {
    Status {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    Enable {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    Disable {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    Reindex {
        project_id: String,
        #[arg(long)]
        json: bool,
    },
    Search {
        project_id: String,
        query: String,
        #[arg(long, default_value_t = 10)]
        limit: u32,
        #[arg(long)]
        json: bool,
    },
}
