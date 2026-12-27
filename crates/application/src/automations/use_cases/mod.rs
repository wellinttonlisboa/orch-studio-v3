//! Automation use cases (triggers, schedules, runs, and dispatch).

mod delete_event_trigger;
mod delete_scheduled_routine;
mod dispatch_automation_event;
mod execute_automation_action;
mod list_automation_runs;
mod list_event_triggers;
mod list_scheduled_routines;
mod preview_schedule;
mod run_scheduled_routine_now;
mod take_due_routines;
mod upsert_event_trigger;
mod upsert_scheduled_routine;

pub use delete_event_trigger::{DeleteEventTriggerHandler, DeleteEventTriggerQuery};
pub use delete_scheduled_routine::{DeleteScheduledRoutineHandler, DeleteScheduledRoutineQuery};
pub use dispatch_automation_event::{
    DispatchAutomationEventHandler, DispatchAutomationEventOutput, DispatchAutomationEventQuery,
};
pub use execute_automation_action::{
    ExecuteAutomationActionHandler, ExecuteAutomationActionInput, ExecuteAutomationActionOutput,
};
pub use list_automation_runs::{
    ListAutomationRunsHandler, ListAutomationRunsOutput, ListAutomationRunsQuery,
};
pub use list_event_triggers::{
    ListEventTriggersHandler, ListEventTriggersOutput, ListEventTriggersQuery,
};
pub use list_scheduled_routines::{
    ListScheduledRoutinesHandler, ListScheduledRoutinesOutput, ListScheduledRoutinesQuery,
};
pub use preview_schedule::PreviewScheduleHandler;
pub use run_scheduled_routine_now::{
    RunScheduledRoutineNowHandler, RunScheduledRoutineNowOutput, RunScheduledRoutineNowQuery,
};
pub use take_due_routines::TakeDueRoutinesHandler;
pub use upsert_event_trigger::{UpsertEventTriggerHandler, UpsertEventTriggerQuery};
pub use upsert_scheduled_routine::{UpsertScheduledRoutineHandler, UpsertScheduledRoutineQuery};
