//! [`CardStageChange`].

use domain::{Card, CardId, CardStage, HookTiming, ProjectId};

use crate::automations::use_cases::{DispatchAutomationEventHandler, DispatchAutomationEventQuery};
use crate::shared::ports::PortError;
use crate::stage_hook::use_cases::{ExecuteStageHooksHandler, ExecuteStageHooksQuery};
use crate::worktree::use_cases::ask_remove_card_worktree::{
    AskRemoveCardWorktreeHandler, AskRemoveCardWorktreeQuery,
};
use crate::worktree::use_cases::materialize_card_worktree::{
    MaterializeCardWorktreeHandler, MaterializeCardWorktreeQuery,
};

/// Event of the automations for a card that changed its stage.
const STAGE_CHANGED: &str = "card_stage_changed";

/// What happens around a change of stage, whoever makes the card go on: the button, an approved
/// gate, or a verdict.
pub struct CardStageChange<'a> {
    /// Commands of the project for the stages.
    pub hooks: ExecuteStageHooksHandler<'a>,
    /// Creates the folder where the card is implemented.
    pub worktrees: MaterializeCardWorktreeHandler<'a>,
    /// Asks before a Done card loses its folder.
    pub asks: AskRemoveCardWorktreeHandler<'a>,
    /// Automations that wait for a change of stage.
    pub automations: DispatchAutomationEventHandler<'a>,
}

impl CardStageChange<'_> {
    /// Runs the hooks that may keep the card out of `target`. No board may be held meanwhile.
    pub async fn before(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        target: CardStage,
    ) -> Result<(), PortError> {
        if target == CardStage::Done {
            return Ok(());
        }
        self.run_hooks(project_id, card_id, target, HookTiming::PreStage).await
    }

    /// Tells everyone that the card left `from`. The change is done: a failure here is in the
    /// history of the hooks and of the automations, and does not undo it.
    pub async fn after(&self, project_id: &ProjectId, card: &Card, from: CardStage) {
        let stage = card.stage();
        if stage == from {
            return;
        }
        if stage > from {
            let _ = self.run_hooks(project_id, card.id(), from, HookTiming::PostStage).await;
            let query = MaterializeCardWorktreeQuery {
                project_id: project_id.as_str().to_owned(),
                card_id: card.id().as_str().to_owned(),
            };
            let _ = self.worktrees.handle(query).await;
        }
        if stage == CardStage::Done {
            let _ = self
                .asks
                .handle(AskRemoveCardWorktreeQuery {
                    project_id: project_id.as_str().to_owned(),
                    card_id: card.id().as_str().to_owned(),
                    reason: "done".to_owned(),
                })
                .await;
        }
        let event = DispatchAutomationEventQuery {
            event_kind: STAGE_CHANGED.to_owned(),
            project_id: project_id.as_str().to_owned(),
            card_id: Some(card.id().as_str().to_owned()),
            stage: Some(stage.as_str().to_owned()),
        };
        let _ = self.automations.handle(event).await;
    }

    async fn run_hooks(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        stage: CardStage,
        timing: HookTiming,
    ) -> Result<(), PortError> {
        let query = ExecuteStageHooksQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
            stage: stage.as_str().to_owned(),
            timing,
        };
        self.hooks.handle(query).await.map(|_| ())
    }
}
