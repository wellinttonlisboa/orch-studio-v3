use orch_domain::StageHook;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageHookDto {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub stage: String,
    pub timing: String,
    pub name: String,
    pub command: String,
    pub timeout_secs: u64,
    pub fail_closed: bool,
    pub enabled: bool,
}

impl From<&StageHook> for StageHookDto {
    fn from(value: &StageHook) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().map(str::to_owned),
            stage: value.stage().as_str().to_owned(),
            timing: value.timing().as_str().to_owned(),
            name: value.name().to_owned(),
            command: value.command().to_owned(),
            timeout_secs: value.timeout_secs(),
            fail_closed: value.fail_closed(),
            enabled: value.enabled(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertStageHookBody {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub stage: String,
    pub timing: String,
    pub name: String,
    pub command: String,
    pub timeout_secs: u64,
    pub fail_closed: bool,
    pub enabled: bool,
}
