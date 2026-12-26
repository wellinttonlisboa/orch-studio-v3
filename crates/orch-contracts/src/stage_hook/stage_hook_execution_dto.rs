use orch_domain::StageHookExecution;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageHookExecutionDto {
    pub hook_id: String,
    pub card_id: String,
    pub stage: String,
    pub timing: String,
    pub exit_code: i32,
    pub stdout_excerpt: String,
    pub stderr_excerpt: String,
    pub duration_ms: i64,
    pub succeeded: bool,
    pub executed_at_unix_ms: i64,
}

impl From<&StageHookExecution> for StageHookExecutionDto {
    fn from(value: &StageHookExecution) -> Self {
        Self {
            hook_id: value.hook_id().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            stage: value.stage().as_str().to_owned(),
            timing: value.timing().as_str().to_owned(),
            exit_code: value.exit_code(),
            stdout_excerpt: value.stdout_excerpt().to_owned(),
            stderr_excerpt: value.stderr_excerpt().to_owned(),
            duration_ms: value.duration_ms(),
            succeeded: value.succeeded(),
            executed_at_unix_ms: value.executed_at_unix_ms(),
        }
    }
}
