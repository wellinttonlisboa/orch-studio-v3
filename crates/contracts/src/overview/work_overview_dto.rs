//! What happened in every project.

use application::overview::use_cases::{EndedWork, WorkOverview};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::agent_run::AgentRunSummaryDto;

/// A run that ended, with the name of what it was for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct EndedWorkDto {
    /// The run.
    pub run: AgentRunSummaryDto,
    /// Id of the project.
    pub project_id: String,
    /// Name of the card or of the conversation, or empty.
    pub title: String,
}

/// What agents learned in a project and waits for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectProposalsDto {
    /// Id of the project.
    pub project_id: String,
    /// How many.
    pub count: u32,
}

/// What was done, and what agents learned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WorkOverviewDto {
    /// How the person is called, when something here tells it.
    pub person_name: Option<String>,
    /// Runs of today that ended well.
    pub completed_today: u32,
    /// Runs of today that failed.
    pub failed_today: u32,
    /// The last runs that ended today, newest first.
    pub ended: Vec<EndedWorkDto>,
    /// When each delivered card went to production, in RFC 3339.
    pub delivered_at: Vec<String>,
    /// Only the projects that have some.
    pub proposals: Vec<ProjectProposalsDto>,
}

impl From<WorkOverview> for WorkOverviewDto {
    fn from(value: WorkOverview) -> Self {
        let ended = |own: EndedWork| EndedWorkDto {
            run: own.run.into(),
            project_id: own.project_id.as_str().to_owned(),
            title: own.title,
        };
        let proposals = value.proposals.into_iter();
        Self {
            person_name: value.person_name,
            completed_today: value.completed_today,
            failed_today: value.failed_today,
            ended: value.ended.into_iter().map(ended).collect(),
            delivered_at: value.delivered_at,
            proposals: proposals
                .map(|(id, count)| ProjectProposalsDto {
                    project_id: id.as_str().to_owned(),
                    count,
                })
                .collect(),
        }
    }
}
