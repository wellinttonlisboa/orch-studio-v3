//! [`CardsByBranch`].

use std::collections::HashMap;

use domain::{Card, MergeRequestSummary, ProjectId};

use crate::board::ports::BoardRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Cards of a board by the branch that each one has.
pub(super) struct CardsByBranch(HashMap<String, Card>);

impl CardsByBranch {
    /// Reads them.
    pub(super) async fn read(
        boards: &dyn BoardRepository,
        specs: &dyn CardWorktreeSpecRepository,
        project_id: &ProjectId,
    ) -> Result<Self, PortError> {
        let board = boards.load(project_id).await?;
        let specs = specs.list(project_id).await?;
        let cards = specs.iter().filter_map(|spec| {
            Some((spec.branch_name().as_str().to_owned(), board.card(spec.card_id())?.clone()))
        });
        Ok(Self(cards.collect()))
    }

    /// The card whose branch a merge request brings.
    pub(super) fn of(&self, merge_request: &MergeRequestSummary) -> Option<Card> {
        let (branch, card) = self.0.get_key_value(&merge_request.source_branch)?;
        merge_request.brings(branch).then(|| card.clone())
    }
}
