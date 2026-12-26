//! Search, usage, and diagnostics.

use super::OrchRuntime;
use super::agents::AgentPorts;
use super::board::BoardPorts;
use super::foundation::Foundation;
use super::knowledge::KnowledgePorts;
use super::project::ProjectPorts;
use super::records::RecordsPorts;
use orch_application::doctor::ports::{ConfigDiskUsagePort, EnvironmentProbe};
use orch_application::provider_usage::ports::ProviderUsageCollectorPort;
use orch_application::read_model::ports::ReadModelIndex;
use orch_infrastructure::doctor::{FsConfigDiskUsage, OsEnvironmentProbe};
use orch_infrastructure::provider_usage::DetectedCliProviderUsageCollector;
use orch_infrastructure::read_model::{ReadModelSources, SqliteWorkspaceReadModel};
use std::sync::Arc;

/// Search, usage, and diagnostics.
pub(super) struct InsightPorts {
    pub(super) read_model_index: Arc<dyn ReadModelIndex>,
    pub(super) provider_usage_collector: Arc<dyn ProviderUsageCollectorPort>,
    pub(super) config_disk_usage: Arc<dyn ConfigDiskUsagePort>,
    pub(super) environment: Arc<dyn EnvironmentProbe>,
}

impl InsightPorts {
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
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
        let provider_usage_collector: Arc<dyn ProviderUsageCollectorPort> =
            Arc::new(DetectedCliProviderUsageCollector::new(
                Arc::clone(&agents.agents),
                Arc::clone(&base.clock),
            ));
        Self { read_model_index, provider_usage_collector, config_disk_usage, environment }
    }
}

impl OrchRuntime {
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

    /// Provider quota collector port.
    #[must_use]
    pub fn provider_usage_collector(&self) -> &dyn ProviderUsageCollectorPort {
        self.insight.provider_usage_collector.as_ref()
    }

    /// Workspace SQLite read-model index.
    #[must_use]
    pub fn read_model_index(&self) -> &dyn ReadModelIndex {
        self.insight.read_model_index.as_ref()
    }
}
