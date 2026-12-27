use clap::Subcommand;

#[derive(Subcommand)]
pub enum KnowledgeCommands {
    Adr {
        #[command(subcommand)]
        command: KnowledgeEntityCommands,
    },
    Rule {
        #[command(subcommand)]
        command: KnowledgeEntityCommands,
    },
    Memory {
        #[command(subcommand)]
        command: MemoryCommands,
    },
    Search {
        project_id: String,
        #[arg(required = true)]
        words: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum MemoryCommands {
    List {
        project_id: String,
    },
    Create {
        project_id: String,
        text: String,
        #[arg(long, default_value = "fact")]
        kind: String,
        #[arg(long, default_value = "team")]
        owner: String,
    },
    Update {
        project_id: String,
        id: String,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        owner: Option<String>,
    },
    Delete {
        project_id: String,
        id: String,
    },
}

#[derive(Subcommand)]
pub enum KnowledgeEntityCommands {
    List {
        project_id: String,
    },
    Create {
        project_id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        context: Option<String>,
        #[arg(long)]
        decision: Option<String>,
        #[arg(long)]
        consequences: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        severity: Option<String>,
        #[arg(long)]
        scope: Option<String>,
        #[arg(long)]
        pattern: Option<String>,
    },
    Show {
        project_id: String,
        id: String,
    },
    Update {
        project_id: String,
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        context: Option<String>,
        #[arg(long)]
        decision: Option<String>,
        #[arg(long)]
        consequences: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        severity: Option<String>,
        #[arg(long)]
        scope: Option<String>,
        #[arg(long)]
        pattern: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    Delete {
        project_id: String,
        id: String,
    },
}
