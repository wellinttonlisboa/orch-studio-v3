use clap::Subcommand;

#[derive(Subcommand)]
pub enum ProjectsCommands {
    List,
    Add {
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        id: Option<String>,
    },
    Remove {
        id: String,
    },
}
