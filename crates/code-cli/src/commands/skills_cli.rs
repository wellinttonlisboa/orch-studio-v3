use clap::Subcommand;

#[derive(Subcommand)]
pub enum SkillsCommands {
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    Show {
        #[arg(long)]
        project: String,
        slug: String,
        #[arg(long)]
        json: bool,
    },
    Save {
        #[arg(long)]
        project: String,
        slug: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        body_file: Option<String>,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long, value_delimiter = ',')]
        tags: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    Delete {
        #[arg(long)]
        project: String,
        slug: String,
    },
}
