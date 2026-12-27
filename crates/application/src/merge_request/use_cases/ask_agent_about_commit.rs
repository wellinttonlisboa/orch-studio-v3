//! [`AskAgentAboutCommitHandler`].

use domain::AgentRunSnapshot;

use super::agent_request::commit_prompt;
use crate::merge_request::services::{CardBranches, CardFix};
use crate::shared::ports::PortError;

/// Asks the agent of a card to solve why a commit was refused.
#[derive(Debug, Clone)]
pub struct AskAgentAboutCommitCommand {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// What the checks of the repository wrote.
    pub output: String,
}

/// Starts the agent in the folder of the card with what the checks of the repository wrote.
pub struct AskAgentAboutCommitHandler<'a> {
    branches: CardBranches<'a>,
    fix: CardFix<'a>,
}

impl<'a> AskAgentAboutCommitHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(branches: CardBranches<'a>, fix: CardFix<'a>) -> Self {
        Self { branches, fix }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        command: AskAgentAboutCommitCommand,
    ) -> Result<AgentRunSnapshot, PortError> {
        let own = self.branches.find(&command.project_id, &command.card_id).await?;
        let folder = own.open_folder()?.to_owned();
        let prompt = commit_prompt(own.spec.branch_name().as_str(), &command.output);
        self.fix.start(own.project_id, &own.card_id, folder, prompt).await
    }
}
