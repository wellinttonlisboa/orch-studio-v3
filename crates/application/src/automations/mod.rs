//! Automations — event triggers, schedules, and run history.

mod automation_action_runner;
pub mod ports;
pub mod use_cases;

pub use automation_action_runner::{
    AutomationActionDeps, AutomationActionRequest, AutomationActionResult, AutomationActionRunner,
};
