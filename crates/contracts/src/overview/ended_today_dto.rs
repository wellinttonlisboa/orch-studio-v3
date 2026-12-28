//! What agents ended today.

use application::overview::use_cases::{EndedToday, EndedWork};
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

/// The runs that ended today.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct EndedTodayDto {
    /// How many, in every project.
    pub total: u32,
    /// The last ones, newest first, as many as were asked for.
    pub runs: Vec<EndedWorkDto>,
}

impl From<EndedWork> for EndedWorkDto {
    fn from(value: EndedWork) -> Self {
        Self {
            run: value.run.into(),
            project_id: value.project_id.as_str().to_owned(),
            title: value.title,
        }
    }
}

impl From<EndedToday> for EndedTodayDto {
    fn from(value: EndedToday) -> Self {
        Self {
            total: u32::try_from(value.total).unwrap_or(u32::MAX),
            runs: value.runs.into_iter().map(Into::into).collect(),
        }
    }
}
