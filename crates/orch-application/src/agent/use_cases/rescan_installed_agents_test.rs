//! Rescan handler tests.

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use orch_domain::{
        AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, DetectedAgent,
        InstalledAgentsSnapshot,
    };

    use crate::agent::ports::InstalledAgentsStore;
    use crate::agent::use_cases::rescan_installed_agents::{
        RescanInstalledAgentsHandler, RescanInstalledAgentsQuery,
    };
    use crate::shared::ports::PortError;

    struct StubStore;

    #[async_trait]
    impl InstalledAgentsStore for StubStore {
        async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
            Ok(sample_snapshot())
        }

        async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
            Ok(sample_snapshot())
        }
    }

    fn sample_snapshot() -> InstalledAgentsSnapshot {
        let kind = AgentKind::new(AgentKindSlug::new("generic").expect("slug"), "Generic", 1)
            .expect("kind");
        let agent = DetectedAgent::new(
            kind,
            false,
            None,
            None,
            AgentCapabilityProfile::declared_fallback(AgentCapabilities::HEADLESS),
        );
        InstalledAgentsSnapshot::new("2020-01-01T00:00:00Z".to_owned(), vec![agent])
    }

    #[tokio::test]
    async fn handler_delegates_to_store_rescan() {
        let handler = RescanInstalledAgentsHandler::new(&StubStore);
        let out = handler.handle(RescanInstalledAgentsQuery).await.expect("rescan");
        assert_eq!(out.snapshot.detected_at(), "2020-01-01T00:00:00Z");
    }
}
