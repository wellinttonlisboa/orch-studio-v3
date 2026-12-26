use orch_domain::HookTiming;

pub struct ExecuteStageHooksQuery {
    pub project_id: String,
    pub card_id: String,
    pub stage: String,
    pub timing: HookTiming,
}
