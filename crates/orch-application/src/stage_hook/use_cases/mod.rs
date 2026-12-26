//! Inbound handlers for stage hook configuration and execution.

mod delete_stage_hook;
mod execute_stage_hooks;
mod list_card_stage_hook_executions;
mod list_stage_hooks;
mod upsert_stage_hook;

pub use delete_stage_hook::{DeleteStageHookHandler, DeleteStageHookQuery};
pub use execute_stage_hooks::{
    ExecuteStageHooksHandler, ExecuteStageHooksOutput, ExecuteStageHooksQuery,
};
pub use list_card_stage_hook_executions::{
    ListCardStageHookExecutionsHandler, ListCardStageHookExecutionsOutput,
    ListCardStageHookExecutionsQuery,
};
pub use list_stage_hooks::{ListStageHooksHandler, ListStageHooksOutput, ListStageHooksQuery};
pub use upsert_stage_hook::{UpsertStageHookHandler, UpsertStageHookQuery};
