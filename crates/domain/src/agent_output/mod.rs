//! What an agent does while it works, in the same words for every CLI.
//!
//! Each CLI has its own stream; a reader turns it into [`AgentOutputChange`]s, and
//! [`AgentOutputLog`] keeps the result. Nothing outside the readers knows the name of a CLI.

mod agent_item;
mod agent_item_kind;
mod agent_item_state;
mod agent_output_change;
mod agent_output_log;
mod agent_request;
mod agent_request_answer;
mod agent_request_error;
mod agent_usage;
mod context_window;
mod diff_line;
mod file_change;
mod plan_step;
mod usage_limit;

pub use agent_item::AgentItem;
pub use agent_item_kind::AgentItemKind;
pub use agent_item_state::AgentItemState;
pub use agent_output_change::AgentOutputChange;
pub use agent_output_log::{AgentOutputLog, AgentOutputUpdate};
pub use agent_request::{AgentAsk, AgentRequest, AskedOption, AskedQuestion, RunAllowance};
pub use agent_request_answer::{AgentRequestAnswer, QuestionAnswer};
pub use agent_request_error::AgentRequestError;
pub use agent_usage::{AgentUsage, UsageCoverage};
pub use context_window::ContextWindow;
pub use diff_line::{DiffLine, DiffLineKind};
pub use file_change::{FileChange, FileChangeKind};
pub use plan_step::{PlanStep, PlanStepState};
pub use usage_limit::UsageLimit;
