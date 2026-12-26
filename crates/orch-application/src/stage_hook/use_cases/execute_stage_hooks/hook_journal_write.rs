use orch_domain::{CardId, CardJourneyStep, HookTiming, ProjectId};

pub(super) struct HookJournalWrite {
    pub project_id: ProjectId,
    pub card_id: CardId,
    pub stage: CardJourneyStep,
    pub hook_name: String,
    pub timing: HookTiming,
    pub succeeded: bool,
    pub duration_ms: i64,
    pub created_at_unix_ms: i64,
    pub hook_id: String,
}
