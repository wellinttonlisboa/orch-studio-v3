//! Automation HTTP / IPC DTOs.

mod automation_run_dto;
mod event_trigger_dto;
mod schedule_preview_dto;
mod scheduled_routine_dto;

pub use automation_run_dto::AutomationRunDto;
pub use event_trigger_dto::{EventTriggerDto, UpsertEventTriggerBody};
pub use schedule_preview_dto::SchedulePreviewDto;
pub use scheduled_routine_dto::{ScheduledRoutineDto, UpsertScheduledRoutineBody};
