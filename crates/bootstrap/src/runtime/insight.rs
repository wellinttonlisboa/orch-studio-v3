//! Search and diagnostics.

use super::Runtime;
use super::board::BoardPorts;
use super::foundation::Foundation;
use super::knowledge::KnowledgePorts;
use super::project::ProjectPorts;
use super::records::RecordsPorts;
use application::doctor::ports::{ConfigDiskUsagePort, EnvironmentProbe};
use application::doctor::use_cases::project_facts::ProjectFactsReader;
use application::doctor::use_cases::run_doctor::RunDoctorHandler;
use application::read_model::ports::ReadModelIndex;
use infrastructure::doctor::{FsConfigDiskUsage, OsEnvironmentProbe};
use infrastructure::read_model::{ReadModelSources, SqliteWorkspaceReadModel};
use std::sync::Arc;

/// Search and diagnostics.
pub(super) struct InsightPorts {
    pub(super) read_model_index: Arc<dyn ReadModelIndex>,
    pub(super) config_disk_usage: Arc<dyn ConfigDiskUsagePort>,
    pub(super) environment: Arc<dyn EnvironmentProbe>,
}

impl InsightPorts {
    pub(super) fn wire(
        base: &Foundation,
        board: &BoardPorts,
        project: &ProjectPorts,
        knowledge: &KnowledgePorts,
        records: &RecordsPorts,
    ) -> Self {
        let read_model_index: Arc<dyn ReadModelIndex> = Arc::new(SqliteWorkspaceReadModel::new(
            &base.config_dir,
            ReadModelSources {
                projects: Arc::clone(&project.projects),
                boards: Arc::clone(&board.boards),
                sprints: Arc::clone(&board.sprints),
                skills: Arc::clone(&knowledge.skills),
                adrs: Arc::clone(&knowledge.adrs),
                memories: Arc::clone(&knowledge.memories),
                rules: Arc::clone(&knowledge.rules),
                metrics: Arc::clone(&records.session_metrics),
            },
        ));
        let config_disk_usage: Arc<dyn ConfigDiskUsagePort> = Arc::new(FsConfigDiskUsage);
        let environment: Arc<dyn EnvironmentProbe> = Arc::new(OsEnvironmentProbe);
        Self { read_model_index, config_disk_usage, environment }
    }
}

impl Runtime {
    /// Checks this computer and its projects.
    #[must_use]
    pub fn doctor(&self) -> RunDoctorHandler<'_> {
        RunDoctorHandler {
            environment: self.environment(),
            agents: self.agent_store(),
            clock: self.clock(),
            projects: self.projects(),
            facts: ProjectFactsReader {
                inspector: self.workspace_inspector(),
                git_inspector: self.git_workspace_inspector(),
                config_reader: self.project_config_reader(),
            },
        }
    }

    /// Shared probe of the system.
    #[must_use]
    pub fn environment_arc(&self) -> Arc<dyn EnvironmentProbe> {
        Arc::clone(&self.insight.environment)
    }

    /// Host environment probe for doctor.
    #[must_use]
    pub fn environment(&self) -> &dyn EnvironmentProbe {
        self.insight.environment.as_ref()
    }

    /// Config directory disk usage probe.
    #[must_use]
    pub fn config_disk_usage(&self) -> &dyn ConfigDiskUsagePort {
        self.insight.config_disk_usage.as_ref()
    }

    /// Workspace SQLite read-model index.
    #[must_use]
    pub fn read_model_index(&self) -> &dyn ReadModelIndex {
        self.insight.read_model_index.as_ref()
    }
}
