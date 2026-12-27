use clap::Subcommand;

#[derive(Subcommand)]
pub enum KnowledgeCommands {
    /// ADR commands.
    Adr {
        #[command(subcommand)]
        command: KnowledgeEntityCommands,
    },
    /// Rule commands.
    Rule {
        #[command(subcommand)]
        command: KnowledgeEntityCommands,
    },
    /// Memory commands.
    Memory {
        #[command(subcommand)]
        command: KnowledgeEntityCommands,
    },
}

#[derive(Subcommand)]
pub enum KnowledgeEntityCommands {
    List {
        project_id: String,
        #[arg(long)]
        tag: Option<String>,
    },
    Create {
        project_id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        content: Option<String>,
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
        source: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        tags: Option<String>,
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
        content: Option<String>,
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
        source: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        tags: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    Delete {
        project_id: String,
        id: String,
    },
}
