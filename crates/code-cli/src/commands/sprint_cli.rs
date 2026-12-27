use clap::Subcommand;

#[derive(Subcommand)]
pub enum SprintCommands {
    List {
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long, default_value = "false")]
        global: bool,
    },
    Create {
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long, default_value = "false")]
        global: bool,
        name: String,
        #[arg(long, default_value = "")]
        goal: String,
        #[arg(long)]
        start: i64,
        #[arg(long)]
        end: Option<i64>,
    },
    Show {
        sprint_id: String,
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long, default_value = "false")]
        global: bool,
    },
    Update {
        sprint_id: String,
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long, default_value = "false")]
        global: bool,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        goal: Option<String>,
        #[arg(long)]
        start: Option<i64>,
        #[arg(long)]
        end: Option<i64>,
        #[arg(long)]
        status: Option<String>,
    },
    Report {
        sprint_id: String,
        #[arg(long)]
        project_id: Option<String>,
        #[arg(long, default_value = "false")]
        global: bool,
    },
}
