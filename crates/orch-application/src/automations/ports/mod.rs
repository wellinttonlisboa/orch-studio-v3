//! Outbound ports for automations.

mod automation_action_executor;
mod automation_run_repository;
mod event_trigger_repository;
mod scheduled_routine_repository;

pub use automation_action_executor::{
    AutomationActionExecutor, AutomationActionRequest, AutomationActionResult,
};
pub use automation_run_repository::{AutomationRunListCriteria, AutomationRunRepository};
pub use event_trigger_repository::EventTriggerRepository;
pub use scheduled_routine_repository::ScheduledRoutineRepository;
