//! [`GetWorkOverviewHandler`].

use domain::{AgentRunStatus, Board, CardStage, Project, ProjectId, UsagePeriod};

use crate::agent_run::ports::AgentRunHistory;
use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::git::ports::GitIdentity;
use crate::knowledge::ports::MemoryProposals;
use crate::project::ports::ProjectRepository;
use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::{Clock, PortError};
use crate::usage::ports::UsageCalendar;

/// What was done, and what agents learned.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkOverview {
    /// How the person is called. None when nothing here tells it.
    pub person_name: Option<String>,
    /// Runs of today that ended well.
    pub completed_today: u32,
    /// Runs of today that failed.
    pub failed_today: u32,
    /// When each delivered card went to production, as the files of the team tell.
    pub delivered_at: Vec<String>,
    /// Projects where something that an agent learned waits for the person, and how many.
    pub proposals: Vec<(ProjectId, u32)>,
}

/// What the overview is made of.
#[derive(Clone, Copy)]
pub struct WorkOverviewPorts<'a> {
    /// Projects of this computer.
    pub projects: &'a dyn ProjectRepository,
    /// Runs that ended.
    pub history: &'a dyn AgentRunHistory,
    /// Cards.
    pub boards: &'a dyn BoardRepository,
    /// Deployments of the cards.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Conversations.
    pub sessions: &'a dyn AgentSessionRepository,
    /// What agents learned.
    pub proposals: &'a dyn MemoryProposals,
    /// Days of this computer.
    pub calendar: &'a dyn UsageCalendar,
    /// Who the person says to be.
    pub settings: &'a dyn AppSettingsRepository,
    /// Who signs the commits.
    pub git_identity: &'a dyn GitIdentity,
    /// The moment of now.
    pub clock: &'a dyn Clock,
}

impl WorkOverviewPorts<'_> {
    /// The projects that the person did not put away.
    pub(super) async fn projects_in_use(&self) -> Result<Vec<Project>, PortError> {
        let projects = self.projects.list().await?.into_iter();
        Ok(projects.filter(|own| own.catalog().archived_at_unix_ms().is_none()).collect())
    }

    pub(super) fn start_of_today(&self) -> u64 {
        let today = self.calendar.starts(UsagePeriod::Days(1), self.clock.unix_millis());
        today.first().copied().unwrap_or_default()
    }
}

/// Puts together the work of every project in use.
pub struct GetWorkOverviewHandler<'a> {
    ports: WorkOverviewPorts<'a>,
}

impl<'a> GetWorkOverviewHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: WorkOverviewPorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case. A project whose folder is gone does not hide the others.
    /// `project_id` keeps only that project; none is every project in use.
    pub async fn handle(&self, project_id: Option<ProjectId>) -> Result<WorkOverview, PortError> {
        let ports = &self.ports;
        let mut projects = ports.projects_in_use().await?;
        if let Some(wanted) = &project_id {
            projects.retain(|own| own.id() == wanted);
        }
        let mut overview =
            WorkOverview { person_name: self.person_name().await?, ..WorkOverview::default() };
        for project in &projects {
            let id = project.id();
            let waiting = ports.proposals.list(id).await?.len();
            if waiting > 0 {
                let count = u32::try_from(waiting).unwrap_or(u32::MAX);
                overview.proposals.push((id.clone(), count));
            }
            if let Ok(board) = ports.boards.load(id).await {
                overview.delivered_at.extend(self.deliveries(id, &board).await);
            }
        }
        for (ended_in, run) in ports.history.ended_since(ports.start_of_today()).await? {
            if projects.iter().all(|own| *own.id() != ended_in) {
                continue;
            }
            match run.snapshot.status() {
                AgentRunStatus::Completed => overview.completed_today += 1,
                AgentRunStatus::Failed => overview.failed_today += 1,
                AgentRunStatus::Idle | AgentRunStatus::Running | AgentRunStatus::Stopped => {}
            }
        }
        Ok(overview)
    }

    /// What the person wrote in the settings comes before what Git knows.
    async fn person_name(&self) -> Result<Option<String>, PortError> {
        let settings = self.ports.settings.load().await?;
        let written = settings.developer_profile().name().map(str::trim);
        match written.filter(|own| !own.is_empty()) {
            Some(own) => Ok(Some(own.to_owned())),
            None => Ok(self.ports.git_identity.name().await),
        }
    }

    async fn deliveries(&self, project_id: &ProjectId, board: &Board) -> Vec<String> {
        let mut found = Vec::new();
        for card in board.cards().iter().filter(|own| own.stage() == CardStage::Done) {
            // One that cannot be read is only missing from the count.
            let Ok(record) = self.ports.rollouts.load(project_id, card, None).await else {
                continue;
            };
            let at = record.production().and_then(|own| own.deployed_at());
            found.extend(at.map(str::to_owned));
        }
        found
    }
}
