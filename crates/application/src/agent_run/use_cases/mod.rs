//! Agent run use cases. A run id is unique, so whoever has it needs nothing else.

mod answer_agent_run;
mod change_plan_reminder;
mod get_agent_run_output;
mod list_agent_runs;
mod list_plan_reminders;
mod list_working_agents;
mod stop_agent_run;
mod subscribe_agent_run;

pub use answer_agent_run::{AnswerAgentRunHandler, AnswerAgentRunQuery};
pub use change_plan_reminder::{ChangePlanReminderHandler, ChangePlanReminderQuery};
pub use get_agent_run_output::{
    GetAgentRunOutputHandler, GetAgentRunOutputOutput, GetAgentRunOutputQuery,
};
pub use list_agent_runs::{ListAgentRunsHandler, ListAgentRunsOutput, ListAgentRunsQuery};
pub use list_plan_reminders::ListPlanRemindersHandler;
pub use list_working_agents::{ListWorkingAgentsHandler, WorkingAgent};
pub use stop_agent_run::{StopAgentRunHandler, StopAgentRunOutput, StopAgentRunQuery};
pub use subscribe_agent_run::{
    SubscribeAgentRunHandler, SubscribeAgentRunOutput, SubscribeAgentRunQuery,
};
