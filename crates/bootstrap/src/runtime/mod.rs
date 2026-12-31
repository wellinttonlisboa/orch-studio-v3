//! [`Runtime`], put together context by context.

mod activity;
mod agent_runs;
mod agent_updates;
mod agents;
mod automation;
mod board;
mod card_git;
mod flow;
mod foundation;
mod initiative;
mod insight;
mod issue;
mod knowledge;
mod mcp;
mod merge_request;
mod notifications;
mod overview;
mod project;
mod records;
mod registry;
mod request_queue;
mod session;
mod settings;
mod system;
mod test_doubles;
mod usage;
mod vault;
mod worktree;

use std::path::{Path, PathBuf};

use application::shared::ports::{Clock, PortError};
use infrastructure::project::persistence::default_config_dir;

use activity::ActivityPorts;
use agent_runs::AgentRunPorts;
use agent_updates::AgentUpdateAdapters;
use agents::AgentPorts;
use automation::AutomationPorts;
use board::BoardPorts;
use card_git::CardGitPorts;
use flow::FlowPorts;
use foundation::Foundation;
use initiative::{InitiativePorts, InitiativeWire};
use insight::InsightPorts;
use issue::IssuePorts;
use knowledge::KnowledgePorts;
use mcp::McpPorts;
use merge_request::MergeRequestPorts;
use notifications::NotificationsPorts;
use project::ProjectPorts;
use records::RecordsPorts;
use registry::RegistryPorts;
use request_queue::RequestQueuePorts;
use session::SessionPorts;
use settings::SettingsPorts;
use system::SystemPorts;
pub use test_doubles::TestDoubles;
use usage::UsagePorts;
use vault::VaultPorts;
use worktree::WorktreePorts;

/// Every port with its adapter, for the driving adapters. Each context declares its ports, wires
/// them, and gives access to them in its own file.
pub struct Runtime {
    base: Foundation,
    activity: ActivityPorts,
    agent_runs: AgentRunPorts,
    agent_updates: AgentUpdateAdapters,
    agents: AgentPorts,
    automation: AutomationPorts,
    board: BoardPorts,
    card_git: CardGitPorts,
    flow: FlowPorts,
    initiative: InitiativePorts,
    insight: InsightPorts,
    issue: IssuePorts,
    knowledge: KnowledgePorts,
    mcp: McpPorts,
    merge_request: MergeRequestPorts,
    notifications: NotificationsPorts,
    project: ProjectPorts,
    records: RecordsPorts,
    registry: RegistryPorts,
    request_queue: RequestQueuePorts,
    session: SessionPorts,
    settings: SettingsPorts,
    system: SystemPorts,
    usage: UsagePorts,
    vault: VaultPorts,
    worktree: WorktreePorts,
}

impl Runtime {
    /// Production bootstrap.
    pub async fn bootstrap() -> Result<Self, PortError> {
        let base = Foundation::prepare(default_config_dir(), false).await?;
        Self::wire(base, TestDoubles::default()).await
    }

    /// Isolated bootstrap for integration tests (nothing outside `config_dir` is read).
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir(config_dir: PathBuf) -> Result<Self, PortError> {
        Self::bootstrap_with_test_doubles(config_dir, TestDoubles::default()).await
    }

    /// Isolated bootstrap with stand-ins for the adapters that start programs.
    #[doc(hidden)]
    pub async fn bootstrap_with_test_doubles(
        config_dir: PathBuf,
        doubles: TestDoubles,
    ) -> Result<Self, PortError> {
        Self::wire(Foundation::prepare(config_dir, true).await?, doubles).await
    }

    /// The order follows what each context needs from the others.
    async fn wire(base: Foundation, doubles: TestDoubles) -> Result<Self, PortError> {
        let settings = SettingsPorts::wire(&base);
        let records = RecordsPorts::wire(&base);
        let request_queue = RequestQueuePorts::wire(&base);
        let vault = VaultPorts::wire(&base).await?;
        let project = ProjectPorts::wire(&base).await?;
        let registry = RegistryPorts::wire(&base, &project);
        let issue = IssuePorts::wire(&base, &project, &doubles)?;
        let worktree = WorktreePorts::wire(&base);
        let card_git = CardGitPorts::wire();
        let flow = FlowPorts::wire(&base, &project);
        let agents = AgentPorts::wire(&base, &project).await;
        let agent_updates = AgentUpdateAdapters::wire(&base)?;
        let knowledge = KnowledgePorts::wire(&base, &agents, &project, &doubles)?;
        let mcp = McpPorts::wire(&base, &project, &vault, &doubles)?;
        let merge_request = MergeRequestPorts::wire(&doubles)?;
        let system = SystemPorts::wire(&base)?;
        let session = SessionPorts::wire(&base);
        let notifications = NotificationsPorts::wire(&base);
        let board = BoardPorts::wire(&base, &project, &doubles);
        let activity = ActivityPorts::wire(&base);
        let agent_runs = AgentRunPorts::wire(
            &base, &agents, &project, &board, &session, &flow, &vault, &records, &settings,
            &knowledge, &system, &activity, &doubles,
        );
        let insight = InsightPorts::wire(&base, &board, &project, &knowledge, &records);
        let usage = UsagePorts::wire(&base, &agents, &doubles)?;
        let automation = AutomationPorts::wire(
            &base, &agents, &board, &project, &worktree, &vault, &records, &insight, &settings,
            doubles,
        );
        let initiative = InitiativePorts::wire(InitiativeWire {
            base: &base,
            project: &project,
            board: &board,
            worktree: &worktree,
            agent_runs: &agent_runs,
            agents: &agents,
            issue: &issue,
            activity: &activity,
        });
        let runtime = Self {
            base,
            activity,
            agent_runs,
            agent_updates,
            agents,
            automation,
            board,
            card_git,
            flow,
            initiative,
            insight,
            issue,
            knowledge,
            mcp,
            merge_request,
            notifications,
            project,
            records,
            registry,
            request_queue,
            session,
            settings,
            system,
            usage,
            vault,
            worktree,
        };
        runtime.activity.fill(activity::publisher(&runtime));
        Ok(runtime)
    }

    /// Keeps the database small. Meant for a quiet moment.
    pub async fn tidy_storage(&self) -> Result<(), PortError> {
        self.base.database.tidy(self.base.clock.unix_millis()).await
    }

    /// Clock port.
    #[must_use]
    pub fn clock(&self) -> &dyn Clock {
        self.base.clock.as_ref()
    }

    /// Configuration folder.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.base.config_dir
    }
}
