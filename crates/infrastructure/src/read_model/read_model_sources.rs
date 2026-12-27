//! Repository dependencies for building the workspace read model.

use std::sync::Arc;

use application::board::ports::BoardRepository;
use application::knowledge::ports::{AdrRepository, MemoryRepository, ProjectRuleRepository};
use application::project::ports::ProjectRepository;
use application::quality::ports::SessionMetricRepository;
use application::skills::ports::SkillRepository;
use application::sprints::ports::SprintRepository;

/// Project-scoped repositories used to rebuild the SQLite workspace index.
pub struct ReadModelSources {
    /// Registered projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Board snapshots per project.
    pub boards: Arc<dyn BoardRepository>,
    /// Sprint rows per project.
    pub sprints: Arc<dyn SprintRepository>,
    /// Skills catalog per project.
    pub skills: Arc<dyn SkillRepository>,
    /// Architecture decision records.
    pub adrs: Arc<dyn AdrRepository>,
    /// Project memories.
    pub memories: Arc<dyn MemoryRepository>,
    /// Lint / steering rules.
    pub rules: Arc<dyn ProjectRuleRepository>,
    /// Session metrics for quality summaries.
    pub metrics: Arc<dyn SessionMetricRepository>,
}
