//! What a stage hook is in the files and in the database.

use application::shared::ports::PortError;
use domain::{HookTiming, ProjectId, StageHook, StageHookCreateParams, StageHookId};
use serde::{Deserialize, Serialize};

use crate::shared::stored_stage::stored_work_stage;

/// `.code/stage-hooks.json`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct StageHooksFile {
    #[serde(default)]
    pub(super) hooks: Vec<StoredStageHook>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredStageHook {
    pub(super) id: String,
    pub(super) stage: String,
    pub(super) timing: String,
    pub(super) name: String,
    pub(super) command: String,
    pub(super) timeout_secs: u64,
    pub(super) fail_closed: bool,
    pub(super) enabled: bool,
}

impl StoredStageHook {
    pub(super) fn new(hook: &StageHook) -> Self {
        Self {
            id: hook.id().as_str().to_owned(),
            stage: hook.stage().as_str().to_owned(),
            timing: hook.timing().as_str().to_owned(),
            name: hook.name().to_owned(),
            command: hook.command().to_owned(),
            timeout_secs: hook.timeout_secs(),
            fail_closed: hook.fail_closed(),
            enabled: hook.enabled(),
        }
    }

    pub(super) fn restore(
        self,
        project_id: Option<&ProjectId>,
        confirmed: bool,
    ) -> Result<StageHook, PortError> {
        let invalid = |what: &str| PortError::Repository(format!("stage hook: invalid {what}"));
        StageHook::new(StageHookCreateParams {
            id: StageHookId::new(self.id).map_err(PortError::rejected)?,
            project_id: project_id.map(|id| id.as_str().to_owned()),
            stage: stored_work_stage(&self.stage).ok_or_else(|| invalid("stage"))?,
            timing: HookTiming::from_str_token(&self.timing).ok_or_else(|| invalid("timing"))?,
            name: self.name,
            command: self.command,
            timeout_secs: self.timeout_secs,
            fail_closed: self.fail_closed,
            enabled: self.enabled,
            confirmed,
        })
        .map_err(PortError::rejected)
    }
}
