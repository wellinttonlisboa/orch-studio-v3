use orch_domain::StageHookExecution;

pub struct ExecuteStageHooksOutput {
    pub executions: Vec<StageHookExecution>,
}
