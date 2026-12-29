//! [`ListEndedWorkHandler`].

use std::collections::HashMap;

use domain::{AgentRunOwner, Board, Card, ProjectId};

use super::WorkOverviewPorts;
use crate::agent_run::AgentRunSummary;
use crate::shared::ports::PortError;

/// Nobody reads more than this in a screen.
const MOST: usize = 500;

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

/// The runs that ended today.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EndedToday {
    /// How many, in every project.
    pub total: usize,
    /// The last ones, newest first.
    pub runs: Vec<EndedWork>,
}

/// Lists the runs that ended today, as many as the screen asks for.
pub struct ListEndedWorkHandler<'a> {
    ports: WorkOverviewPorts<'a>,
}

impl<'a> ListEndedWorkHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: WorkOverviewPorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case. Names are only looked for in the runs that are given back.
    /// `project_id` keeps only that project; none is every project in use.
    pub async fn handle(
        &self,
        limit: usize,
        project_id: Option<ProjectId>,
    ) -> Result<EndedToday, PortError> {
        let mut projects = self.ports.projects_in_use().await?;
        if let Some(wanted) = &project_id {
            projects.retain(|own| own.id() == wanted);
        }
        let mut ended = self.ports.history.ended_since(self.ports.start_of_today()).await?;
        ended.retain(|(id, _)| projects.iter().any(|own| own.id() == id));
        let mut told = EndedToday { total: ended.len(), runs: Vec::new() };
        let mut boards = HashMap::new();
        for (project_id, run) in ended.into_iter().take(limit.min(MOST)) {
            let title = self.title(&project_id, &run, &mut boards).await;
            told.runs.push(EndedWork { run, project_id, title });
        }
        Ok(told)
    }

    async fn title(
        &self,
        project_id: &ProjectId,
        run: &AgentRunSummary,
        boards: &mut HashMap<String, Option<Board>>,
    ) -> String {
        match run.snapshot.owner() {
            AgentRunOwner::Card(id) => {
                let key = project_id.as_str();
                if !boards.contains_key(key) {
                    let board = self.ports.boards.load(project_id).await.ok();
                    boards.insert(key.to_owned(), board);
                }
                let board = boards.get(key).and_then(Option::as_ref);
                board.and_then(|own| own.card(id)).map_or_default(Card::title).into()
            }
            AgentRunOwner::Conversation(id) => {
                let session = self.ports.sessions.get(project_id, id).await.ok().flatten();
                session.map_or_default(|own| own.title().to_owned())
            }
        }
    }
}
