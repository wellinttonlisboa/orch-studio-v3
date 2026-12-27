//! [`SkillsTooLong`].

use thiserror::Error;

/// The skills of an agent do not fit in what a CLI takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("agent.skills_too_long")]
pub struct SkillsTooLong;
