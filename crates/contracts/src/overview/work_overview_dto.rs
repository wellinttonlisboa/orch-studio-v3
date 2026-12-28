//! What happened in every project.

use application::overview::use_cases::WorkOverview;
use serde::{Deserialize, Serialize};
use specta::Type;

/// What agents learned in a project and waits for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectProposalsDto {
    /// Id of the project.
    pub project_id: String,
    /// How many.
    pub count: u32,
}

/// What was done, and what agents learned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkOverviewDto {
    /// How the person is called, when something here tells it.
    pub person_name: Option<String>,
    /// Runs of today that ended well.
    pub completed_today: u32,
    /// Runs of today that failed.
    pub failed_today: u32,
    /// When each delivered card went to production, in RFC 3339.
    pub delivered_at: Vec<String>,
    /// Only the projects that have some.
    pub proposals: Vec<ProjectProposalsDto>,
}

impl From<WorkOverview> for WorkOverviewDto {
    fn from(value: WorkOverview) -> Self {
        let proposals = value.proposals.into_iter();
        Self {
            person_name: value.person_name,
            completed_today: value.completed_today,
            failed_today: value.failed_today,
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
