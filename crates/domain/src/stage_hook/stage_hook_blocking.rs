//! Pure rules for fail-closed stage hooks blocking transitions.

use super::hook_definition::StageHook;
use super::stage_hook_execution::StageHookExecution;

/// Returns true when a fail-closed pre-stage hook failed and must block the transition.
#[must_use]
pub fn pre_stage_transition_blocked(
    hooks: &[StageHook],
    executions: &[StageHookExecution],
) -> bool {
    for hook in hooks {
        if !hook.enabled() || !hook.fail_closed() {
            continue;
        }
        let ran = executions.iter().find(|e| e.hook_id().as_str() == hook.id().as_str());
        match ran {
            Some(exec) if !exec.succeeded() => return true,
            None => return true,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardId;
    use crate::board::CardStage;
    use crate::stage_hook::{
        HookTiming, StageHook, StageHookCreateParams, StageHookExecution,
        StageHookExecutionCreateParams, StageHookId,
    };

    fn hook(fail_closed: bool) -> StageHook {
        StageHook::new(StageHookCreateParams {
            id: StageHookId::new("h1").expect("id"),
            project_id: None,
            stage: CardStage::Implement,
            timing: HookTiming::PreStage,
            name: "t".into(),
            command: "true".into(),
            timeout_secs: 10,
            fail_closed,
            enabled: true,
            confirmed: true,
        })
        .expect("hook")
    }

    fn exec(succeeded: bool) -> StageHookExecution {
        StageHookExecution::new(StageHookExecutionCreateParams {
            hook_id: StageHookId::new("h1").expect("id"),
            card_id: CardId::new("c1").expect("card"),
            stage: CardStage::Implement,
            timing: HookTiming::PreStage,
            exit_code: i32::from(!succeeded),
            stdout_excerpt: String::new(),
            stderr_excerpt: String::new(),
            duration_ms: 1,
            succeeded,
            executed_at_unix_ms: 0,
        })
        .expect("exec")
    }

    #[test]
    fn blocks_when_fail_closed_hook_fails() {
        assert!(pre_stage_transition_blocked(&[hook(true)], &[exec(false)]));
    }

    #[test]
    fn does_not_block_when_hook_passes() {
        assert!(!pre_stage_transition_blocked(&[hook(true)], &[exec(true)]));
    }

    #[test]
    fn does_not_block_when_not_fail_closed() {
        assert!(!pre_stage_transition_blocked(&[hook(false)], &[exec(false)]));
    }
}
