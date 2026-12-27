use domain::StageHook;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Configured stage hook (project or global scope).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageHookDto {
    /// Stable hook id.
    pub id: String,
    /// Project id when not global.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Journey stage token.
    pub stage: String,
    /// `pre_stage` or `post_stage`.
    pub timing: String,
    /// Display name.
    pub name: String,
    /// Shell command.
    pub command: String,
    /// Command timeout in seconds.
    pub timeout_secs: u64,
    /// When true, pre-stage failure blocks transition.
    pub fail_closed: bool,
    /// When false, the hook is skipped.
    pub enabled: bool,
    /// False while it waits for a person of this computer to let it run.
    pub confirmed: bool,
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
            confirmed: value.confirmed(),
        }
    }
}

/// Upsert payload for a stage hook.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertStageHookBody {
    /// Stable hook id.
    pub id: String,
    /// Project id when not global.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Journey stage token.
    pub stage: String,
    /// Hook timing token.
    pub timing: String,
    /// Display name.
    pub name: String,
    /// Shell command.
    pub command: String,
    /// Timeout seconds.
    pub timeout_secs: u64,
    /// Fail-closed flag for pre-stage hooks.
    pub fail_closed: bool,
    /// Enabled flag.
    pub enabled: bool,
}
