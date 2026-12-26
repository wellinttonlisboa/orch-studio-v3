//! Sync rules handler tests.

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use orch_domain::{
        CanonicalProjectRules, DisplayName, InstalledAgentsSnapshot, Project, ProjectId,
        ProjectPath,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::agent::ports::{
        AgentProvider, AgentRegistry, AgentRuleSynchronizer, AgentTelemetryParser,
        CanonicalRulesLoader, InstalledAgentsStore,
    };
    use crate::agent::use_cases::sync_agent_rules::{SyncAgentRulesHandler, SyncAgentRulesQuery};
    use crate::project::ports::ProjectRepository;
    use crate::shared::ports::PortError;

    struct TrackingStore {
        rescanned: AtomicBool,
    }

    #[async_trait]
    impl InstalledAgentsStore for TrackingStore {
        async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
            Ok(InstalledAgentsSnapshot::new("2020-01-01T00:00:00Z".to_owned(), Vec::new()))
        }

        async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
            self.rescanned.store(true, Ordering::SeqCst);
            Ok(InstalledAgentsSnapshot::new("2020-01-01T00:00:00Z".to_owned(), Vec::new()))
        }
    }

    struct StubProjects(Project);

    #[async_trait]
    impl ProjectRepository for StubProjects {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(vec![self.0.clone()])
        }

        async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
            Ok((self.0.id() == id).then(|| self.0.clone()))
        }

        async fn save(&self, _project: &Project) -> Result<(), PortError> {
            Ok(())
        }

        async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct StubRules;

    #[async_trait]
    impl CanonicalRulesLoader for StubRules {
        async fn load(&self, _project_id: &ProjectId) -> Result<CanonicalProjectRules, PortError> {
            Ok(CanonicalProjectRules::new("# Rules".to_owned()))
        }
    }

    struct EmptyRegistry;

    impl AgentRegistry for EmptyRegistry {
        fn providers(&self) -> &[Box<dyn AgentProvider>] {
            &[]
        }

        fn telemetry_parsers(&self) -> &[Box<dyn AgentTelemetryParser>] {
            &[]
        }

        fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>] {
            &[]
        }

        fn hook_installers(&self) -> &[Box<dyn crate::agent::ports::AgentHookInstaller>] {
            &[]
        }
    }

    #[tokio::test]
    async fn rescan_when_detection_snapshot_empty() {
        let store = TrackingStore { rescanned: AtomicBool::new(false) };
        let id = ProjectId::new("p1").expect("id");
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new("/tmp/demo").expect("path"),
        )
        .expect("project");
        let projects = StubProjects(project);
        let handler = SyncAgentRulesHandler::new(&projects, &EmptyRegistry, &store, &StubRules);
        handler
            .handle(SyncAgentRulesQuery { project_id: "p1".to_owned(), agent_kind: None })
            .await
            .expect("sync");
        assert!(store.rescanned.load(Ordering::SeqCst));
    }
}
