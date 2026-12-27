use clap::Subcommand;

#[derive(Subcommand)]
pub enum QuestionsCommands {
    List {
        #[arg(long)]
        project: String,
        #[arg(long)]
        card: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Answer {
        #[arg(long)]
        project: String,
        #[arg(long)]
        question: String,
        #[arg(long)]
        answer: String,
        #[arg(long)]
        json: bool,
    },
}
