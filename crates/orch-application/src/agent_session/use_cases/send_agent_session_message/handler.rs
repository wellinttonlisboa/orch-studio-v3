//! [`SendAgentSessionMessageHandler`].

use super::output::SendAgentSessionMessageOutput;
use super::query::SendAgentSessionMessageQuery;
use crate::agent_session::ports::{
    AgentSessionRepository, AgentSessionTurnOutcome, AgentSessionTurnRunner,
};
use crate::mcp::use_cases::{ConnectMcpServersHandler, ConnectMcpServersQuery};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{
    AgentExecutionSettings, AgentSessionId, AgentSessionMessage, AgentSessionMessageRole,
    AgentSessionStatus, AgentTask, PermissionCeiling, ProjectId, session_turn_prompt,
};

/// Conversation text sent with each turn; some provider CLIs take it as one argument, and Linux
/// caps an argument at 128 KiB.
const MAX_CONVERSATION_CHARS: usize = 30_000;

/// Appends a user turn and runs the configured provider.
pub struct SendAgentSessionMessageHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sessions: &'a dyn AgentSessionRepository,
    runner: &'a dyn AgentSessionTurnRunner,
    clock: &'a dyn Clock,
    mcp: ConnectMcpServersHandler<'a>,
}

impl<'a> SendAgentSessionMessageHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sessions: &'a dyn AgentSessionRepository,
        runner: &'a dyn AgentSessionTurnRunner,
        clock: &'a dyn Clock,
        mcp: ConnectMcpServersHandler<'a>,
    ) -> Self {
        Self { projects, sessions, runner, clock, mcp }
    }

    /// Runs one conversational turn and persists messages.
    pub async fn handle(
        &self,
        query: SendAgentSessionMessageQuery,
    ) -> Result<SendAgentSessionMessageOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let session_id = AgentSessionId::new(query.session_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut session = self
            .sessions
            .get(&project_id, &session_id)
            .await?
            .ok_or_else(|| PortError::Validation("session not found".to_owned()))?;
        if session.status() == AgentSessionStatus::Running {
            return Err(PortError::Validation("session is already running".to_owned()));
        }
        let mcp_servers = self
            .mcp
            .handle(ConnectMcpServersQuery {
                project_id: project_id.clone(),
                profile: None,
                allowed: Vec::new(),
            })
            .await?;
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let user_message =
            AgentSessionMessage::new(AgentSessionMessageRole::User, query.content.clone(), now)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        session.messages_mut().push(user_message);
        session.mark_running(now).map_err(|e| PortError::Validation(e.to_string()))?;
        self.sessions.save(&session).await?;

        // Sessions have no profile and nobody to approve mid-turn: what needs approval is refused.
        let task = AgentTask {
            provider_slug: session.provider_slug().to_owned(),
            prompt: session_turn_prompt(session.messages(), MAX_CONVERSATION_CHARS),
            settings: AgentExecutionSettings::without_profile(PermissionCeiling::ApprovalRequired),
            mcp_servers,
        };
        match self.runner.run_turn(&session_id, project.path(), task).await {
            Ok(AgentSessionTurnOutcome::Stopped) => {
                let latest = self
                    .sessions
                    .get(&project_id, &session_id)
                    .await?
                    .ok_or_else(|| PortError::Validation("session not found".to_owned()))?;
                Ok(SendAgentSessionMessageOutput { session: latest })
            }
            Ok(AgentSessionTurnOutcome::AssistantMessage(assistant_text)) => {
                let done = i64::try_from(self.clock.unix_millis())
                    .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
                let assistant_message = AgentSessionMessage::new(
                    AgentSessionMessageRole::Assistant,
                    assistant_text,
                    done,
                )
                .map_err(|e| PortError::Validation(e.to_string()))?;
                session.messages_mut().push(assistant_message);
                session.mark_idle(done);
                self.sessions.save(&session).await?;
                Ok(SendAgentSessionMessageOutput { session })
            }
            Err(err) => {
                let fail_now = i64::try_from(self.clock.unix_millis())
                    .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
                if session.status() != AgentSessionStatus::Stopped {
                    session.mark_failed(fail_now);
                    self.sessions.save(&session).await?;
                }
                Err(err)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use orch_domain::{
        AgentSession, AgentSessionCreateParams, AgentSessionId, AgentSessionStatus,
        McpServerConfig, McpServerId, McpServerScope, ProjectId, ProjectPath, SecretKey,
        SecretMetadata, SecretRef, SecretScope, VaultBackendKind,
    };

    use crate::agent_session::ports::{
        AgentSessionRepository, AgentSessionTurnOutcome, AgentSessionTurnRunner,
    };
    use crate::mcp::ports::McpServerRepository;
    use crate::project::ports::ProjectRepository;
    use crate::shared::ports::{Clock, PortError};
    use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
    use crate::vault::use_cases::ResolveAuthorizedSecretHandler;

    use super::*;

    /// No server is configured, so the vault is never read.
    struct Empty;

    #[async_trait]
    impl McpServerRepository for Empty {
        async fn list(&self, _: &McpServerScope) -> Result<Vec<McpServerConfig>, PortError> {
            Ok(vec![])
        }

        async fn get(
            &self,
            _: &McpServerScope,
            _: &McpServerId,
        ) -> Result<Option<McpServerConfig>, PortError> {
            Ok(None)
        }

        async fn save(&self, _: &McpServerConfig) -> Result<(), PortError> {
            Ok(())
        }

        async fn delete(&self, _: &McpServerScope, _: &McpServerId) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[async_trait]
    impl SecretStorePort for Empty {
        async fn put(&self, _: &SecretRef, _: &[u8]) -> Result<(), PortError> {
            Ok(())
        }

        async fn get(&self, _: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
            Ok(None)
        }

        async fn delete(&self, _: &SecretRef) -> Result<(), PortError> {
            Ok(())
        }

        fn backend_kind(&self) -> VaultBackendKind {
            VaultBackendKind::EncryptedLocalFallback
        }
    }

    #[async_trait]
    impl SecretMetadataRepository for Empty {
        async fn list(&self, _: &SecretScope) -> Result<Vec<SecretMetadata>, PortError> {
            Ok(vec![])
        }

        async fn find(
            &self,
            _: &SecretScope,
            _: &SecretKey,
        ) -> Result<Option<SecretMetadata>, PortError> {
            Ok(None)
        }

        async fn save(&self, _: &SecretMetadata) -> Result<(), PortError> {
            Ok(())
        }

        async fn delete(&self, _: &SecretScope, _: &SecretKey) -> Result<(), PortError> {
            Ok(())
        }

        async fn count_for_project(&self, _: &ProjectId) -> Result<u32, PortError> {
            Ok(0)
        }

        async fn count_global(&self) -> Result<u32, PortError> {
            Ok(0)
        }

        async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError> {
            Ok(vec![])
        }
    }

    fn no_servers() -> ConnectMcpServersHandler<'static> {
        ConnectMcpServersHandler::new(&Empty, ResolveAuthorizedSecretHandler::new(&Empty, &Empty))
    }

    struct FixedClock {
        millis: u64,
    }

    impl Clock for FixedClock {
        fn unix_millis(&self) -> u64 {
            self.millis
        }

        fn now_rfc3339(&self) -> String {
            "1970-01-01T00:00:00Z".to_owned()
        }
    }

    struct MemProjects {
        path: ProjectPath,
    }

    #[async_trait]
    impl ProjectRepository for MemProjects {
        async fn save(&self, _: &orch_domain::Project) -> Result<(), PortError> {
            Ok(())
        }

        async fn find_by_id(
            &self,
            id: &ProjectId,
        ) -> Result<Option<orch_domain::Project>, PortError> {
            Ok(Some(
                orch_domain::Project::new(
                    id.clone(),
                    orch_domain::DisplayName::new("Demo").expect("name"),
                    self.path.clone(),
                    orch_domain::ProjectCatalogFields::default(),
                )
                .expect("project"),
            ))
        }

        async fn list(&self) -> Result<Vec<orch_domain::Project>, PortError> {
            Ok(vec![])
        }

        async fn remove(&self, _: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct MemSessions {
        inner: tokio::sync::Mutex<Option<AgentSession>>,
    }

    #[async_trait]
    impl AgentSessionRepository for MemSessions {
        async fn list(&self, _: &ProjectId) -> Result<Vec<AgentSession>, PortError> {
            Ok(vec![])
        }

        async fn get(
            &self,
            _: &ProjectId,
            _: &AgentSessionId,
        ) -> Result<Option<AgentSession>, PortError> {
            Ok(self.inner.lock().await.clone())
        }

        async fn save(&self, session: &AgentSession) -> Result<(), PortError> {
            *self.inner.lock().await = Some(session.clone());
            Ok(())
        }

        async fn delete(&self, _: &ProjectId, _: &AgentSessionId) -> Result<(), PortError> {
            Ok(())
        }

        async fn find_by_id(
            &self,
            session_id: &AgentSessionId,
        ) -> Result<Option<AgentSession>, PortError> {
            let session = self.inner.lock().await;
            Ok(session.as_ref().filter(|s| s.id() == session_id).cloned())
        }
    }

    struct StopStubRunner {
        sessions: Arc<MemSessions>,
        project_id: ProjectId,
        session_id: AgentSessionId,
    }

    #[async_trait]
    impl AgentSessionTurnRunner for StopStubRunner {
        async fn stop_turn(&self, _: &AgentSessionId) {}

        async fn run_turn(
            &self,
            _: &AgentSessionId,
            _: &ProjectPath,
            _: AgentTask,
        ) -> Result<AgentSessionTurnOutcome, PortError> {
            let mut session =
                self.sessions.get(&self.project_id, &self.session_id).await?.expect("session");
            session.mark_stopped(2);
            self.sessions.save(&session).await?;
            Ok(AgentSessionTurnOutcome::Stopped)
        }
    }

    #[tokio::test]
    async fn stopped_turn_preserves_stopped_status() {
        let project_id = ProjectId::new("p1").expect("id");
        let session_id = AgentSessionId::new("s1").expect("id");
        let path = ProjectPath::new(".").expect("path");
        let session = AgentSession::create(AgentSessionCreateParams {
            id: session_id.clone(),
            project_id: project_id.clone(),
            title: "t".to_owned(),
            provider_slug: "mock".to_owned(),
            created_at_unix_ms: 1,
        })
        .expect("session");

        let sessions =
            Arc::new(MemSessions { inner: tokio::sync::Mutex::new(Some(session.clone())) });
        let projects = MemProjects { path };
        let runner = StopStubRunner {
            sessions: Arc::clone(&sessions),
            project_id: project_id.clone(),
            session_id: session_id.clone(),
        };
        let clock = FixedClock { millis: 3 };
        let handler = SendAgentSessionMessageHandler::new(
            &projects,
            sessions.as_ref(),
            &runner,
            &clock,
            no_servers(),
        );

        let out = handler
            .handle(SendAgentSessionMessageQuery {
                project_id: project_id.as_str().to_owned(),
                session_id: session_id.as_str().to_owned(),
                content: "hi".to_owned(),
            })
            .await
            .expect("ok");

        assert_eq!(out.session.status(), AgentSessionStatus::Stopped);
    }

    struct EchoRunner {
        prompts: tokio::sync::Mutex<Vec<AgentTask>>,
    }

    #[async_trait]
    impl AgentSessionTurnRunner for EchoRunner {
        async fn stop_turn(&self, _: &AgentSessionId) {}

        async fn run_turn(
            &self,
            _: &AgentSessionId,
            _: &ProjectPath,
            task: AgentTask,
        ) -> Result<AgentSessionTurnOutcome, PortError> {
            self.prompts.lock().await.push(task);
            Ok(AgentSessionTurnOutcome::AssistantMessage("noted".to_owned()))
        }
    }

    #[tokio::test]
    async fn the_second_turn_carries_the_first_one() {
        let project_id = ProjectId::new("p1").expect("id");
        let session_id = AgentSessionId::new("s1").expect("id");
        let session = AgentSession::create(AgentSessionCreateParams {
            id: session_id.clone(),
            project_id: project_id.clone(),
            title: "t".to_owned(),
            provider_slug: "claude_code".to_owned(),
            created_at_unix_ms: 1,
        })
        .expect("session");
        let sessions = MemSessions { inner: tokio::sync::Mutex::new(Some(session)) };
        let projects = MemProjects { path: ProjectPath::new(".").expect("path") };
        let runner = EchoRunner { prompts: tokio::sync::Mutex::new(vec![]) };
        let clock = FixedClock { millis: 3 };
        let handler = SendAgentSessionMessageHandler::new(
            &projects,
            &sessions,
            &runner,
            &clock,
            no_servers(),
        );
        for content in ["my name is Ana", "what is my name?"] {
            handler
                .handle(SendAgentSessionMessageQuery {
                    project_id: project_id.as_str().to_owned(),
                    session_id: session_id.as_str().to_owned(),
                    content: content.to_owned(),
                })
                .await
                .expect("turn");
        }

        let tasks = runner.prompts.lock().await.clone();
        assert_eq!(tasks[0].prompt, "my name is Ana");
        assert!(tasks[1].prompt.contains("my name is Ana"));
        assert!(tasks[1].prompt.contains("[assistant]\nnoted"));
        assert!(tasks[1].prompt.ends_with("what is my name?"));
        assert_eq!(tasks[1].provider_slug, "claude_code");
        assert_eq!(tasks[1].settings.permission_ceiling(), PermissionCeiling::ApprovalRequired);
    }
}
