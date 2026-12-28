//! [`GetWorkOverviewHandler`].

use domain::{
    AgentRunOwner, AgentRunStatus, Board, Card, CardStage, Project, ProjectId, UsagePeriod,
};

use crate::agent_run::AgentRunSummary;
use crate::agent_run::ports::AgentRunHistory;
use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::git::ports::GitIdentity;
use crate::knowledge::ports::MemoryProposals;
use crate::project::ports::ProjectRepository;
use crate::settings::ports::AppSettingsRepository;
use crate::shared::ports::{Clock, PortError};
use crate::usage::ports::UsageCalendar;

/// Runs that the screen has room for.
const LAST: usize = 6;

/// A run that ended, with the name of what it was for.
#[derive(Debug, Clone, PartialEq)]
pub struct EndedWork {
    /// The run.
    pub run: AgentRunSummary,
    /// Id of the project.
    pub project_id: ProjectId,
    /// Name of the card or of the conversation. Empty when it cannot be read.
    pub title: String,
}

/// What was done, and what agents learned.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkOverview {
    /// How the person is called. None when nothing here tells it.
    pub person_name: Option<String>,
    /// Runs of today that ended well.
    pub completed_today: u32,
    /// Runs of today that failed.
    pub failed_today: u32,
    /// The last runs that ended today, newest first.
    pub ended: Vec<EndedWork>,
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
    pub async fn handle(&self) -> Result<WorkOverview, PortError> {
        let ports = &self.ports;
        let projects = ports.projects.list().await?;
        let projects: Vec<Project> = projects
            .into_iter()
            .filter(|own| own.catalog().archived_at_unix_ms().is_none())
            .collect();
        let mut overview =
            WorkOverview { person_name: self.person_name().await?, ..WorkOverview::default() };
        let mut boards = Vec::new();
        for project in &projects {
            let id = project.id();
            let waiting = ports.proposals.list(id).await?.len();
            if waiting > 0 {
                let count = u32::try_from(waiting).unwrap_or(u32::MAX);
                overview.proposals.push((id.clone(), count));
            }
            if let Ok(board) = ports.boards.load(id).await {
                overview.delivered_at.extend(self.deliveries(id, &board).await);
                boards.push((id.clone(), board));
            }
        }
        let today = ports.calendar.starts(UsagePeriod::Days(1), ports.clock.unix_millis());
        let today = today.first().copied().unwrap_or_default();
        for (project_id, run) in ports.history.ended_since(today).await? {
            if projects.iter().all(|own| *own.id() != project_id) {
                continue;
            }
            match run.snapshot.status() {
                AgentRunStatus::Completed => overview.completed_today += 1,
                AgentRunStatus::Failed => overview.failed_today += 1,
                AgentRunStatus::Idle | AgentRunStatus::Running | AgentRunStatus::Stopped => {}
            }
            if overview.ended.len() < LAST {
                let title = self.title(&project_id, &run, &boards).await;
                overview.ended.push(EndedWork { run, project_id, title });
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

    async fn title(
        &self,
        project_id: &ProjectId,
        run: &AgentRunSummary,
        boards: &[(ProjectId, Board)],
    ) -> String {
        match run.snapshot.owner() {
            AgentRunOwner::Card(id) => {
                let board = boards.iter().find(|(own, _)| own == project_id);
                board.and_then(|(_, own)| own.card(id)).map_or_default(Card::title).into()
            }
            AgentRunOwner::Conversation(id) => {
                let session = self.ports.sessions.get(project_id, id).await.ok().flatten();
                session.map_or_default(|own| own.title().to_owned())
            }
        }
    }
}
