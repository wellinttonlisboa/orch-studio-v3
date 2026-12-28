//! [`TestDoubles`].

use std::sync::Arc;

use application::agent_run::ports::AgentRunExecutor;
use application::board::ports::CardReviewChecksRunner;
use application::issue::ports::IssueTracker;
use application::knowledge::ports::{KnowledgeServer, SubjectModel};
use application::mcp::ports::McpRegistry;
use application::merge_request::ports::{HostCli, MergeRequestHost};
use application::stage_hook::ports::StageHookRunnerPort;
use application::usage::ports::PlanLimitsReader;
use application::verification::ports::VerificationRunnerPort;
use infrastructure::agent::AgentCommands;
use infrastructure::usage::HistoryFolders;

/// Stand-ins that integration tests put in place of the adapters that start programs.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct TestDoubles {
    /// Runs the checks of a guided review.
    pub review_checks: Option<Arc<dyn CardReviewChecksRunner>>,
    /// Runs the commands of verification gates.
    pub verification_runner: Option<Arc<dyn VerificationRunnerPort>>,
    /// Runs the commands of stage hooks.
    pub stage_hook_runner: Option<Arc<dyn StageHookRunnerPort>>,
    /// Runs agents.
    pub agent_run_executor: Option<Arc<dyn AgentRunExecutor>>,
    /// Commands started instead of the agent CLIs.
    pub agent_commands: Option<Arc<dyn AgentCommands>>,
    /// Reads subjects instead of the models and the services.
    pub subject_model: Option<Arc<dyn SubjectModel>>,
    /// Where agents search what is known, instead of this program.
    pub knowledge_server: Option<Arc<dyn KnowledgeServer>>,
    /// Answers instead of the public MCP registry.
    pub mcp_registry: Option<Arc<dyn McpRegistry>>,
    /// Answers instead of the issue tracker.
    pub issue_tracker: Option<Arc<dyn IssueTracker>>,
    /// Answers instead of the server with the merge requests.
    pub merge_request_host: Option<Arc<dyn MergeRequestHost>>,
    /// Answers instead of the command line of that server.
    pub host_cli: Option<Arc<dyn HostCli>>,
    /// Answers instead of the CLIs about the limits of their plans.
    pub plan_limits: Option<Arc<dyn PlanLimitsReader>>,
    /// Folders in place of the ones where the CLIs keep their sessions.
    pub history_folders: Option<HistoryFolders>,
}
