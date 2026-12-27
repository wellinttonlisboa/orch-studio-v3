//! Agent run use cases. A run id is unique, so whoever has it needs nothing else.

mod answer_agent_run;
mod get_agent_run_output;
mod list_agent_runs;
mod subscribe_agent_run;

pub use answer_agent_run::{AnswerAgentRunHandler, AnswerAgentRunQuery};
pub use get_agent_run_output::{
    GetAgentRunOutputHandler, GetAgentRunOutputOutput, GetAgentRunOutputQuery,
};
pub use list_agent_runs::{ListAgentRunsHandler, ListAgentRunsOutput, ListAgentRunsQuery};
pub use subscribe_agent_run::{
    SubscribeAgentRunHandler, SubscribeAgentRunOutput, SubscribeAgentRunQuery,
};
