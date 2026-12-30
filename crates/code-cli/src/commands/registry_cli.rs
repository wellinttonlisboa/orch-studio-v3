use clap::Subcommand;

#[derive(Subcommand)]
pub enum RegistryCommands {
    Add {
        #[arg(long)]
        url: String,
        #[arg(long = "ref")]
        git_ref: String,
        #[arg(long)]
        layer: String,
        #[arg(long, default_value = "")]
        name: String,
        #[arg(long, default_value = "")]
        project: String,
        #[arg(long)]
        json: bool,
    },
    List {
        #[arg(long)]
        json: bool,
    },
    Sync {
        #[arg(long)]
        project: String,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        approve: bool,
        #[arg(long)]
        keep_pinned: bool,
        #[arg(long)]
        json: bool,
    },
    Pin {
        #[arg(long)]
        project: String,
        #[arg(long)]
        kind: String,
        slug: String,
    },
    Override {
        #[arg(long)]
        project: String,
        #[arg(long)]
        kind: String,
        slug: String,
        #[arg(long)]
        body: Option<String>,
    },
    Trust {
        #[arg(long)]
        project: String,
        hash: String,
    },
    Materialize {
        #[arg(long)]
        project: String,
    },
}
