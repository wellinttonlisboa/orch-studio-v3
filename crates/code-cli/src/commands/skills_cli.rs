use clap::Subcommand;

#[derive(Subcommand)]
pub enum SkillsCommands {
    /// List project skills.
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        json: bool,
    },
    /// Show one skill.
    Show {
        #[arg(long)]
        project: String,
        slug: String,
        #[arg(long)]
        json: bool,
    },
    /// Create or update a skill.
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
    /// Delete a skill.
    Delete {
        #[arg(long)]
        project: String,
        slug: String,
    },
}
