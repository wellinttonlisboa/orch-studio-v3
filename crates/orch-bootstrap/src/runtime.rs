//! Shared runtime handle.

use std::sync::Arc;

use orch_application::agent::ports::{AgentRegistry, CanonicalRulesLoader, InstalledAgentsStore};
use orch_application::agent_profile::StageAgentReader;
use orch_application::agent_profile::ports::{
    AgentProfileRepository, ProjectAgentOverrideStore, ProviderModelCatalogPort,
    StageAgentsRepository,
};
use orch_application::agent_session::ports::{
    AgentSessionRepository, AgentSessionTurnRunner, SessionBehaviorRepository,
    SessionCheckpointRepository, SessionGitSnapshot, SideChatRepository,
};
use orch_application::automations::ports::{
    AutomationActionExecutor, AutomationRunRepository, EventTriggerRepository,
    ScheduledRoutineRepository,
};
use orch_application::automations::use_cases::ExecuteAutomationActionHandler;
use orch_application::board::ports::{
    AgentRunExecutor, AgentRunOutcomeApplier, AgentRunRegistry, BoardRepository, CardArtifactStore,
    CardReviewChecksRunner, CardReviewGitDiff, CardReviewReportStore, CardRolloutStore,
    CardSpecScaffolder, LabelGroupRepository,
};
use orch_application::board::situation::CardSituationReader;
use orch_application::devices::ports::{BearerTokenHasher, DeviceEntropy, DeviceRegistry};
use orch_application::doctor::ports::{ConfigDiskUsagePort, EnvironmentProbe};
use orch_application::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use orch_application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesHandler;
use orch_application::git::ports::{GitRepository, GitWorkspaceInspector};
use orch_application::journal::ports::JournalEntryRepository;
use orch_application::knowledge::ports::{AdrRepository, MemoryRepository, ProjectRuleRepository};
use orch_application::mcp::ports::{
    McpCatalog, McpCheckRepository, McpProbePort, McpRagExposureRepository, McpServerRepository,
    McpSessions, McpSignInFlow,
};
use orch_application::mcp::services::{McpCredentialVault, McpServerLocator, McpTransportResolver};
use orch_application::mcp::use_cases::ConnectMcpServersHandler;
use orch_application::notifications::ports::{
    AttentionAcknowledgementRepository, PushSubscriptionRepository,
};
use orch_application::notifications::use_cases::{
    ListAttentionFeedHandler, ListProjectAttentionItemsDependencies,
    ListProjectAttentionItemsHandler,
};
use orch_application::permissions::ports::{
    InteractiveApprovalRepository, SessionPermissionGrantStore,
};
use orch_application::project::ports::{
    AdditionalRootRepository, GitRepositoryCloner, OrchProjectConfigReader,
    OrchProjectGitPolicyWriter, ProjectInitializer, ProjectRepository, ProjectWorkspace,
    WorkspaceInspector,
};
use orch_application::project_files::ports::{ProjectFileLister, ProjectFileReader};
use orch_application::provider_usage::ports::ProviderUsageCollectorPort;
use orch_application::quality::ports::SessionMetricRepository;
use orch_application::rag::ports::{RagIndexPort, RagRepository, StandaloneRagProjectWorkspace};
use orch_application::read_model::ports::ReadModelIndex;
use orch_application::sdd::ports::SpecKitStore;
use orch_application::settings::ports::{
    AppSettingsRepository, AttentionShortcutSettingsRepository, UsagePrivacySettingsRepository,
};
use orch_application::shared::ports::{Clock, PortError};
use orch_application::skills::ports::{GlobalSkillRepository, SkillRepository};
use orch_application::sprints::ports::SprintRepository;
use orch_application::stage_hook::ports::{
    StageHookExecutionRepository, StageHookRepository, StageHookRunnerPort,
};
use orch_application::terminal::ports::PtyRunner;
use orch_application::terminal::ports::ShellWorkingDirectoryResolver;
use orch_application::terminal::ports::TerminalSessionStore;
use orch_application::vault::ports::{
    SecretMetadataRepository, SecretStorePort, VaultSecretRedactionSourcePort,
};
use orch_application::verification::ports::{
    VerificationGateRepository, VerificationRunRepository, VerificationRunnerPort,
};
use orch_application::worktree::ports::{
    CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository, WorktreeMetadataRepository,
};
use orch_infrastructure::agent::canonical_rules::FsCanonicalRulesLoader;
use orch_infrastructure::agent::{
    BuiltinAgentRegistry, CachedInstalledAgentsStore, CapabilityProbeCache, DetectionServices,
    SearchPathResolver,
};
use orch_infrastructure::agent_profile::{
    FileStageAgentsRepository, RegistryProviderModelCatalog, SqliteAgentProfileRepository,
    TomlProjectAgentOverrideStore,
};
use orch_infrastructure::agent_session::{
    CliAgentSessionTurnRunner, CliSessionGitSnapshot, FileAgentSessionRepository,
    SqliteSessionDurableRepository,
};
use orch_infrastructure::automations::{
    AutomationActionExecutorDeps, SqliteAutomationRunRepository, SqliteEventTriggerRepository,
    SqliteScheduledRoutineRepository, TokioAutomationActionExecutor,
};
use orch_infrastructure::board::{
    CliAgentRunExecutor, CliCardReviewChecksRunner, CliCardReviewGitDiff,
    DefaultAgentRunOutcomeApplier, FileBoardRepository, FileCardSpecScaffolder,
    FsCardArtifactStore, FsCardReviewReportStore, FsCardRolloutStore, InMemoryAgentRunRegistry,
    SqliteLabelGroupRepository,
};
use orch_infrastructure::devices::{
    FileDeviceRegistry, SecureDeviceEntropy, Sha256BearerTokenHasher,
};
use orch_infrastructure::doctor::{FsConfigDiskUsage, OsEnvironmentProbe};
use orch_infrastructure::flow::{FileAgentQuestionRepository, FileApprovalRepository};
use orch_infrastructure::git::{CliGitRepository, CliGitWorkspaceInspector};
use orch_infrastructure::journal::SqliteJournalEntryRepository;
use orch_infrastructure::knowledge::{FileAdrRepository, FileMemoryRepository, FileRuleRepository};
use orch_infrastructure::mcp::{
    BrowserMcpSignIn, BuiltinMcpCatalog, FileMcpCheckRepository, FileMcpRagExposureRepository,
    FileMcpServerRepository, JsonRpcMcpClient, OAuthMcpSessions,
};
use orch_infrastructure::notifications::{
    FileAttentionAcknowledgementRepository, FilePushSubscriptionRepository,
};
use orch_infrastructure::permissions::{
    InMemorySessionPermissionGrantStore, SqliteInteractiveApprovalRepository,
};
use orch_infrastructure::project::CliGitRepositoryCloner;
use orch_infrastructure::project::FsAdditionalRootRepository;
use orch_infrastructure::project::FsOrchProjectConfigReader;
use orch_infrastructure::project::FsOrchProjectGitPolicyWriter;
use orch_infrastructure::project::FsProjectInitializer;
use orch_infrastructure::project::FsWorkspaceInspector;
use orch_infrastructure::project::LocalProjectWorkspace;
use orch_infrastructure::project::persistence::{FileProjectRepository, ensure_config_dir};
use orch_infrastructure::project_files::{FsProjectFileLister, FsProjectFileReader};
use orch_infrastructure::provider_usage::DetectedCliProviderUsageCollector;
use orch_infrastructure::quality::FileSessionMetricRepository;
use orch_infrastructure::rag::{FileRagRepository, FsStandaloneRagProjectWorkspace, LocalRagIndex};
use orch_infrastructure::read_model::{ReadModelSources, SqliteWorkspaceReadModel};
use orch_infrastructure::sdd::FsSpecKitStore;
use orch_infrastructure::settings::{
    FileAppSettingsRepository, FileAttentionShortcutSettingsRepository,
    FileUsagePrivacySettingsRepository,
};
use orch_infrastructure::skills::{
    FileGlobalSkillRepository, FileSkillRepository, global_skills_root,
};
use orch_infrastructure::sprints::FileSprintRepository;
use orch_infrastructure::stage_hook::{
    SqliteStageHookExecutionRepository, SqliteStageHookRepository, TokioStageHookRunner,
};
use orch_infrastructure::system::SystemClock;
use orch_infrastructure::terminal::FsShellWorkingDirectoryResolver;
use orch_infrastructure::terminal::InMemoryTerminalSessionStore;
use orch_infrastructure::terminal::PortablePtyRunner;
use orch_infrastructure::vault::{
    CompositeSecretStore, SqliteSecretMetadataRepository, VaultSecretRedactionSource,
};
use orch_infrastructure::verification::{
    SqliteVerificationGateRepository, SqliteVerificationRunRepository, TokioVerificationRunner,
};
use orch_infrastructure::worktree::{
    CliCardWorktreeGit, CliCardWorktreeGitSync, FileCardWorktreeSpecRepository,
    FileWorktreeMetadataRepository,
};
use std::path::PathBuf;

/// DI-assembled dependencies for adapters and binaries.
pub struct OrchRuntime {
    agents: Arc<dyn AgentRegistry>,
    agent_store: Arc<dyn InstalledAgentsStore>,
    agent_profiles: Arc<dyn AgentProfileRepository>,
    project_agent_overrides: Arc<dyn ProjectAgentOverrideStore>,
    provider_model_catalog: Arc<dyn ProviderModelCatalogPort>,
    projects: Arc<dyn ProjectRepository>,
    workspace: Arc<dyn ProjectWorkspace>,
    environment: Arc<dyn EnvironmentProbe>,
    workspace_inspector: Arc<dyn WorkspaceInspector>,
    project_initializer: Arc<dyn ProjectInitializer>,
    git_repository_cloner: Arc<dyn GitRepositoryCloner>,
    git_workspace_inspector: Arc<dyn GitWorkspaceInspector>,
    orch_project_config_reader: Arc<dyn OrchProjectConfigReader>,
    orch_project_git_policy_writer: Arc<dyn OrchProjectGitPolicyWriter>,
    boards: Arc<dyn BoardRepository>,
    label_groups: Arc<dyn LabelGroupRepository>,
    card_spec_scaffolder: Arc<dyn CardSpecScaffolder>,
    card_artifacts: Arc<dyn CardArtifactStore>,
    card_review_reports: Arc<dyn CardReviewReportStore>,
    card_review_checks: Arc<dyn CardReviewChecksRunner>,
    card_review_git_diff: Arc<dyn CardReviewGitDiff>,
    card_rollouts: Arc<dyn CardRolloutStore>,
    agent_run_executor: Arc<dyn AgentRunExecutor>,
    agent_run_registry: Arc<dyn AgentRunRegistry>,
    git: Arc<dyn GitRepository>,
    pty: Arc<dyn PtyRunner>,
    terminal_sessions: Arc<dyn TerminalSessionStore>,
    journal_entries: Arc<dyn JournalEntryRepository>,
    clock: Arc<dyn Clock>,
    sprints: Arc<dyn SprintRepository>,
    adrs: Arc<dyn AdrRepository>,
    rules: Arc<dyn ProjectRuleRepository>,
    memories: Arc<dyn MemoryRepository>,
    rag: Arc<dyn RagRepository>,
    rag_index: Arc<dyn RagIndexPort>,
    standalone_rag_workspace: Arc<dyn StandaloneRagProjectWorkspace>,
    mcp_servers: Arc<dyn McpServerRepository>,
    mcp_probe: Arc<dyn McpProbePort>,
    mcp_catalog: Arc<dyn McpCatalog>,
    mcp_checks: Arc<dyn McpCheckRepository>,
    mcp_sessions: Arc<dyn McpSessions>,
    mcp_sign_in: Arc<dyn McpSignInFlow>,
    mcp_rag_exposure: Arc<dyn McpRagExposureRepository>,
    canonical_rules: Arc<dyn CanonicalRulesLoader>,
    approvals: Arc<dyn ApprovalRepository>,
    agent_questions: Arc<dyn AgentQuestionRepository>,
    worktrees: Arc<dyn WorktreeMetadataRepository>,
    worktree_specs: Arc<dyn CardWorktreeSpecRepository>,
    worktree_git: Arc<dyn CardWorktreeGit>,
    worktree_git_sync: Arc<dyn CardWorktreeGitSync>,
    additional_roots: Arc<dyn AdditionalRootRepository>,
    app_settings: Arc<dyn AppSettingsRepository>,
    stage_agents: Arc<dyn StageAgentsRepository>,
    skills: Arc<dyn SkillRepository>,
    global_skills: Arc<dyn GlobalSkillRepository>,
    cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver>,
    session_metrics: Arc<dyn SessionMetricRepository>,
    read_model_index: Arc<dyn ReadModelIndex>,
    device_registry: Arc<dyn DeviceRegistry>,
    device_entropy: Arc<dyn DeviceEntropy>,
    bearer_token_hasher: Arc<dyn BearerTokenHasher>,
    push_subscriptions: Arc<dyn PushSubscriptionRepository>,
    attention_acks: Arc<dyn AttentionAcknowledgementRepository>,
    project_file_lister: Arc<dyn ProjectFileLister>,
    project_file_reader: Arc<dyn ProjectFileReader>,
    agent_sessions: Arc<dyn AgentSessionRepository>,
    agent_session_turn_runner: Arc<dyn AgentSessionTurnRunner>,
    interactive_approvals: Arc<dyn InteractiveApprovalRepository>,
    session_permission_grants: Arc<dyn SessionPermissionGrantStore>,
    secret_store: Arc<dyn SecretStorePort>,
    secret_metadata: Arc<dyn SecretMetadataRepository>,
    spec_kit_store: Arc<dyn SpecKitStore>,
    session_checkpoints: Arc<dyn SessionCheckpointRepository>,
    side_chat: Arc<dyn SideChatRepository>,
    session_behavior: Arc<dyn SessionBehaviorRepository>,
    session_git_snapshot: Arc<dyn SessionGitSnapshot>,
    verification_gates: Arc<dyn VerificationGateRepository>,
    verification_runs: Arc<dyn VerificationRunRepository>,
    verification_runner: Arc<dyn VerificationRunnerPort>,
    stage_hooks: Arc<dyn StageHookRepository>,
    stage_hook_executions: Arc<dyn StageHookExecutionRepository>,
    stage_hook_runner: Arc<dyn StageHookRunnerPort>,
    usage_privacy_settings: Arc<dyn UsagePrivacySettingsRepository>,
    vault_secret_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    config_disk_usage: Arc<dyn ConfigDiskUsagePort>,
    provider_usage_collector: Arc<dyn ProviderUsageCollectorPort>,
    config_dir: PathBuf,
    event_triggers: Arc<dyn EventTriggerRepository>,
    scheduled_routines: Arc<dyn ScheduledRoutineRepository>,
    automation_runs: Arc<dyn AutomationRunRepository>,
    automation_action_executor: Arc<dyn AutomationActionExecutor>,
    attention_shortcut_settings: Arc<dyn AttentionShortcutSettingsRepository>,
}

impl OrchRuntime {
    /// Production bootstrap.
    pub async fn bootstrap() -> Result<Self, PortError> {
        Self::bootstrap_internal(
            FileProjectRepository::default_config().config_dir().to_path_buf(),
            false,
            None,
            None,
            None,
            None,
        )
        .await
    }

    /// Isolated bootstrap for integration tests (`config_dir` holds `projects.json`).
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir(config_dir: PathBuf) -> Result<Self, PortError> {
        Self::bootstrap_internal(config_dir, true, None, None, None, None).await
    }

    /// Test bootstrap with an injected guided-review checks runner (no process env).
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir_and_review_checks(
        config_dir: PathBuf,
        card_review_checks: Arc<dyn CardReviewChecksRunner>,
    ) -> Result<Self, PortError> {
        Self::bootstrap_internal(config_dir, true, Some(card_review_checks), None, None, None).await
    }

    /// Test bootstrap with stubbed verification and stage-hook command runners.
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir_and_test_command_runners(
        config_dir: PathBuf,
        verification_runner: Arc<dyn VerificationRunnerPort>,
        stage_hook_runner: Arc<dyn StageHookRunnerPort>,
    ) -> Result<Self, PortError> {
        Self::bootstrap_internal(
            config_dir,
            true,
            None,
            Some((verification_runner, stage_hook_runner)),
            None,
            None,
        )
        .await
    }

    /// Test bootstrap with an injected card agent run executor.
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir_and_agent_run_executor(
        config_dir: PathBuf,
        agent_run_executor: Arc<dyn AgentRunExecutor>,
    ) -> Result<Self, PortError> {
        Self::bootstrap_internal(config_dir, true, None, None, Some(agent_run_executor), None).await
    }

    /// Test bootstrap that runs a shim executable for card agent runs.
    #[doc(hidden)]
    pub async fn bootstrap_with_config_dir_and_agent_run_shim(
        config_dir: PathBuf,
        shim_program: String,
    ) -> Result<Self, PortError> {
        Self::bootstrap_internal(config_dir, true, None, None, None, Some(shim_program)).await
    }

    async fn bootstrap_internal(
        config_dir: PathBuf,
        colocate_device_store: bool,
        card_review_checks_override: Option<Arc<dyn CardReviewChecksRunner>>,
        command_runners_override: Option<(
            Arc<dyn VerificationRunnerPort>,
            Arc<dyn StageHookRunnerPort>,
        )>,
        agent_run_executor_override: Option<Arc<dyn AgentRunExecutor>>,
        agent_run_shim_program: Option<String>,
    ) -> Result<Self, PortError> {
        ensure_config_dir(&config_dir).await?;
        let file_repo = FileProjectRepository::with_config_dir(config_dir.clone());
        let projects: Arc<dyn ProjectRepository> = Arc::new(file_repo);
        let boards: Arc<dyn BoardRepository> =
            Arc::new(FileBoardRepository::new(Arc::clone(&projects), config_dir.join("locks")));
        let card_spec_scaffolder: Arc<dyn CardSpecScaffolder> =
            Arc::new(FileCardSpecScaffolder::new(Arc::clone(&projects)));
        let card_artifacts: Arc<dyn CardArtifactStore> =
            Arc::new(FsCardArtifactStore::new(Arc::clone(&projects)));
        let card_review_reports: Arc<dyn CardReviewReportStore> =
            Arc::new(FsCardReviewReportStore::new(Arc::clone(&card_artifacts)));
        let card_review_checks: Arc<dyn CardReviewChecksRunner> = card_review_checks_override
            .unwrap_or_else(|| Arc::new(CliCardReviewChecksRunner::new()));
        let card_review_git_diff: Arc<dyn CardReviewGitDiff> = Arc::new(CliCardReviewGitDiff);
        let card_rollouts: Arc<dyn CardRolloutStore> =
            Arc::new(FsCardRolloutStore::new(Arc::clone(&card_artifacts)));
        let sprints: Arc<dyn SprintRepository> =
            Arc::new(FileSprintRepository::new(Arc::clone(&projects), config_dir.clone()));
        let adrs: Arc<dyn AdrRepository> = Arc::new(FileAdrRepository::new(Arc::clone(&projects)));
        let rules: Arc<dyn ProjectRuleRepository> =
            Arc::new(FileRuleRepository::new(Arc::clone(&projects)));
        let memories: Arc<dyn MemoryRepository> =
            Arc::new(FileMemoryRepository::new(Arc::clone(&projects)));
        let rag: Arc<dyn RagRepository> = Arc::new(FileRagRepository::new(Arc::clone(&projects)));
        let rag_index: Arc<dyn RagIndexPort> =
            Arc::new(LocalRagIndex::new(Arc::clone(&projects), Arc::clone(&rag)));
        let mcp_servers: Arc<dyn McpServerRepository> =
            Arc::new(FileMcpServerRepository::new(Arc::clone(&projects)));
        let mcp_probe: Arc<dyn McpProbePort> = Arc::new(JsonRpcMcpClient);
        let mcp_catalog: Arc<dyn McpCatalog> = Arc::new(BuiltinMcpCatalog::new());
        let mcp_checks: Arc<dyn McpCheckRepository> =
            Arc::new(FileMcpCheckRepository::new(&config_dir));
        let mcp_rag_exposure: Arc<dyn McpRagExposureRepository> =
            Arc::new(FileMcpRagExposureRepository::new(Arc::clone(&projects)));
        let standalone_rag_workspace: Arc<dyn StandaloneRagProjectWorkspace> =
            Arc::new(FsStandaloneRagProjectWorkspace);
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let capability_cache = Arc::new(CapabilityProbeCache::with_config_dir(config_dir.clone()));
        capability_cache.warm_from_disk().await;
        let detection_services = Arc::new(DetectionServices {
            search_path: Arc::new(SearchPathResolver::new()),
            capability_cache,
            clock: Arc::clone(&clock),
        });
        let agents: Arc<dyn AgentRegistry> =
            Arc::new(BuiltinAgentRegistry::new(Arc::clone(&detection_services)));
        let agent_run_registry: Arc<dyn AgentRunRegistry> =
            Arc::new(InMemoryAgentRunRegistry::new());
        let agent_store: Arc<dyn InstalledAgentsStore> = Arc::new(CachedInstalledAgentsStore::new(
            Arc::clone(&agents),
            Arc::clone(&detection_services.search_path),
            Arc::clone(&clock),
        ));
        let agent_profiles: Arc<dyn AgentProfileRepository> = Arc::new(
            SqliteAgentProfileRepository::with_db_path(config_dir.join("agent_profiles.db")),
        );
        let project_agent_overrides: Arc<dyn ProjectAgentOverrideStore> =
            Arc::new(TomlProjectAgentOverrideStore::new(Arc::clone(&projects)));
        let provider_model_catalog: Arc<dyn ProviderModelCatalogPort> =
            Arc::new(RegistryProviderModelCatalog::new(Arc::clone(&agent_store)));
        let canonical_rules: Arc<dyn CanonicalRulesLoader> =
            Arc::new(FsCanonicalRulesLoader::new(Arc::clone(&projects)));
        let approvals: Arc<dyn ApprovalRepository> =
            Arc::new(FileApprovalRepository::new(Arc::clone(&projects)));
        let agent_questions: Arc<dyn AgentQuestionRepository> =
            Arc::new(FileAgentQuestionRepository::new(Arc::clone(&projects)));
        let worktrees: Arc<dyn WorktreeMetadataRepository> =
            Arc::new(FileWorktreeMetadataRepository::new(Arc::clone(&projects)));
        let worktree_specs: Arc<dyn CardWorktreeSpecRepository> =
            Arc::new(FileCardWorktreeSpecRepository::new(Arc::clone(&projects)));
        let worktree_git: Arc<dyn CardWorktreeGit> = Arc::new(CliCardWorktreeGit);
        let worktree_git_sync: Arc<dyn CardWorktreeGitSync> = Arc::new(CliCardWorktreeGitSync);
        let additional_roots: Arc<dyn AdditionalRootRepository> =
            Arc::new(FsAdditionalRootRepository);
        let app_settings: Arc<dyn AppSettingsRepository> =
            Arc::new(FileAppSettingsRepository::new(config_dir.clone()));
        let stage_agents: Arc<dyn StageAgentsRepository> =
            Arc::new(FileStageAgentsRepository::new(config_dir.clone(), Arc::clone(&projects)));
        let skills: Arc<dyn SkillRepository> =
            Arc::new(FileSkillRepository::new(Arc::clone(&projects)));
        let global_skills: Arc<dyn GlobalSkillRepository> =
            Arc::new(FileGlobalSkillRepository::new(global_skills_root(&config_dir)));
        let cwd_resolver: Arc<dyn ShellWorkingDirectoryResolver> =
            Arc::new(FsShellWorkingDirectoryResolver::new(Arc::clone(&projects)));
        let session_metrics: Arc<dyn SessionMetricRepository> =
            Arc::new(FileSessionMetricRepository::new(Arc::clone(&projects)));
        let read_model_index: Arc<dyn ReadModelIndex> =
            Arc::new(SqliteWorkspaceReadModel::new(ReadModelSources {
                projects: Arc::clone(&projects),
                boards: Arc::clone(&boards),
                sprints: Arc::clone(&sprints),
                skills: Arc::clone(&skills),
                adrs: Arc::clone(&adrs),
                memories: Arc::clone(&memories),
                rules: Arc::clone(&rules),
                metrics: Arc::clone(&session_metrics),
            }));
        let device_registry: Arc<dyn DeviceRegistry> = Arc::new(if colocate_device_store {
            FileDeviceRegistry::with_path(config_dir.join("devices.json"))
        } else {
            FileDeviceRegistry::new()
        });
        let device_entropy: Arc<dyn DeviceEntropy> = Arc::new(SecureDeviceEntropy);
        let bearer_token_hasher: Arc<dyn BearerTokenHasher> = Arc::new(Sha256BearerTokenHasher);
        let push_subscriptions: Arc<dyn PushSubscriptionRepository> =
            Arc::new(FilePushSubscriptionRepository::new());
        let attention_acks: Arc<dyn AttentionAcknowledgementRepository> =
            Arc::new(FileAttentionAcknowledgementRepository::new());
        let project_file_lister: Arc<dyn ProjectFileLister> = Arc::new(FsProjectFileLister::new());
        let project_file_reader: Arc<dyn ProjectFileReader> = Arc::new(FsProjectFileReader::new());
        let agent_sessions: Arc<dyn AgentSessionRepository> =
            Arc::new(FileAgentSessionRepository::new(Arc::clone(&projects)));
        let agent_session_turn_runner: Arc<dyn AgentSessionTurnRunner> =
            Arc::new(CliAgentSessionTurnRunner::new(Arc::clone(&agents), config_dir.join("runs")));
        let interactive_approvals: Arc<dyn InteractiveApprovalRepository> = Arc::new(
            SqliteInteractiveApprovalRepository::with_db_path(config_dir.join("approvals.db")),
        );
        let session_permission_grants: Arc<dyn SessionPermissionGrantStore> =
            Arc::new(InMemorySessionPermissionGrantStore::new());
        let secret_store: Arc<dyn SecretStorePort> = if colocate_device_store {
            Arc::new(CompositeSecretStore::bootstrap_encrypted_fallback(&config_dir)?)
        } else {
            Arc::new(CompositeSecretStore::bootstrap_production(&config_dir).await?)
        };
        let mcp_oauth = Arc::new(OAuthMcpSessions::new(
            &config_dir,
            Arc::clone(&secret_store),
            Arc::clone(&clock),
        )?);
        let mcp_sign_in: Arc<dyn McpSignInFlow> =
            Arc::new(BrowserMcpSignIn::new(Arc::clone(&mcp_oauth)));
        let mcp_sessions: Arc<dyn McpSessions> = mcp_oauth;
        let secret_metadata: Arc<dyn SecretMetadataRepository> = Arc::new(
            SqliteSecretMetadataRepository::with_db_path(config_dir.join("vault_metadata.db")),
        );
        let git_workspace_inspector: Arc<dyn GitWorkspaceInspector> =
            Arc::new(CliGitWorkspaceInspector);
        let spec_kit_store: Arc<dyn SpecKitStore> =
            Arc::new(FsSpecKitStore::new(Arc::clone(&projects)));
        let session_durable: Arc<SqliteSessionDurableRepository> = Arc::new(
            SqliteSessionDurableRepository::with_db_path(config_dir.join("durable_sessions.db")),
        );
        let session_checkpoints: Arc<dyn SessionCheckpointRepository> = session_durable.clone();
        let side_chat: Arc<dyn SideChatRepository> = session_durable.clone();
        let session_behavior: Arc<dyn SessionBehaviorRepository> = session_durable;
        let session_git_snapshot: Arc<dyn SessionGitSnapshot> =
            Arc::new(CliSessionGitSnapshot::new(Arc::clone(&projects)));
        let label_groups: Arc<dyn LabelGroupRepository> =
            Arc::new(SqliteLabelGroupRepository::with_db_path(config_dir.join("label_groups.db")));
        let verification_gates: Arc<dyn VerificationGateRepository> =
            Arc::new(SqliteVerificationGateRepository::with_db_path(
                config_dir.join("verification_gates.db"),
            ));
        let verification_runs: Arc<dyn VerificationRunRepository> = Arc::new(
            SqliteVerificationRunRepository::with_db_path(config_dir.join("verification_runs.db")),
        );
        let verification_runner: Arc<dyn VerificationRunnerPort> =
            if let Some((runner, _)) = command_runners_override.as_ref() {
                Arc::clone(runner)
            } else {
                Arc::new(TokioVerificationRunner::new())
            };
        let stage_hooks: Arc<dyn StageHookRepository> =
            Arc::new(SqliteStageHookRepository::with_db_path(config_dir.join("stage_hooks.db")));
        let stage_hook_executions: Arc<dyn StageHookExecutionRepository> =
            Arc::new(SqliteStageHookExecutionRepository::with_db_path(
                config_dir.join("stage_hook_executions.db"),
            ));
        let stage_hook_runner: Arc<dyn StageHookRunnerPort> =
            if let Some((_, runner)) = command_runners_override {
                runner
            } else {
                Arc::new(TokioStageHookRunner::new())
            };
        let usage_privacy_settings: Arc<dyn UsagePrivacySettingsRepository> =
            Arc::new(FileUsagePrivacySettingsRepository::new(config_dir.clone()));
        let config_disk_usage: Arc<dyn ConfigDiskUsagePort> = Arc::new(FsConfigDiskUsage);
        let vault_secret_redaction: Arc<dyn VaultSecretRedactionSourcePort> =
            Arc::new(VaultSecretRedactionSource::new(
                Arc::clone(&secret_metadata),
                Arc::clone(&secret_store),
            ));
        let environment: Arc<dyn EnvironmentProbe> = Arc::new(OsEnvironmentProbe);
        let workspace_inspector: Arc<dyn WorkspaceInspector> = Arc::new(FsWorkspaceInspector);
        let orch_project_config_reader: Arc<dyn OrchProjectConfigReader> =
            Arc::new(FsOrchProjectConfigReader);
        let journal_entries: Arc<dyn JournalEntryRepository> =
            Arc::new(SqliteJournalEntryRepository::with_db_path(config_dir.join("journal.db")));
        let agent_run_outcome_applier: Arc<dyn AgentRunOutcomeApplier> =
            Arc::new(DefaultAgentRunOutcomeApplier::new(
                Arc::clone(&boards),
                Arc::clone(&card_artifacts),
                Arc::clone(&agent_questions),
                Arc::clone(&journal_entries),
                Arc::clone(&usage_privacy_settings),
                Arc::clone(&vault_secret_redaction),
                Arc::clone(&clock),
            ));
        let agent_run_executor: Arc<dyn AgentRunExecutor> =
            match (agent_run_executor_override, agent_run_shim_program) {
                (Some(executor), _) => executor,
                (None, Some(shim_program)) => Arc::new(CliAgentRunExecutor::shim_for_tests(
                    Arc::clone(&clock),
                    Arc::clone(&agent_run_registry),
                    Arc::clone(&agent_run_outcome_applier),
                    Arc::clone(&usage_privacy_settings),
                    Arc::clone(&vault_secret_redaction),
                    shim_program,
                )),
                (None, None) => Arc::new(CliAgentRunExecutor::new(
                    Arc::clone(&clock),
                    Arc::clone(&agents),
                    Arc::clone(&agent_run_registry),
                    Arc::clone(&agent_run_outcome_applier),
                    Arc::clone(&usage_privacy_settings),
                    Arc::clone(&vault_secret_redaction),
                    config_dir.join("runs"),
                )),
            };
        let automations_db = config_dir.join("automations.db");
        let event_triggers: Arc<dyn EventTriggerRepository> =
            Arc::new(SqliteEventTriggerRepository::with_db_path(automations_db.clone()));
        let scheduled_routines: Arc<dyn ScheduledRoutineRepository> =
            Arc::new(SqliteScheduledRoutineRepository::with_db_path(automations_db.clone()));
        let automation_runs: Arc<dyn AutomationRunRepository> =
            Arc::new(SqliteAutomationRunRepository::with_db_path(automations_db));
        let automation_action_executor: Arc<dyn AutomationActionExecutor> =
            Arc::new(TokioAutomationActionExecutor::new(AutomationActionExecutorDeps {
                environment: Arc::clone(&environment),
                agents: Arc::clone(&agents),
                clock: Arc::clone(&clock),
                projects: Arc::clone(&projects),
                inspector: Arc::clone(&workspace_inspector),
                git_inspector: Arc::clone(&git_workspace_inspector),
                project_config: Arc::clone(&orch_project_config_reader),
                verification_gates: Arc::clone(&verification_gates),
                verification_runs: Arc::clone(&verification_runs),
                verification_runner: Arc::clone(&verification_runner),
                journal: Arc::clone(&journal_entries),
                usage_privacy: Arc::clone(&usage_privacy_settings),
                vault_redaction: Arc::clone(&vault_secret_redaction),
                worktrees: Arc::clone(&worktrees),
                stage_hook_runner: Arc::clone(&stage_hook_runner),
                boards: Arc::clone(&boards),
                sprints: Arc::clone(&sprints),
            }));
        let attention_shortcut_settings: Arc<dyn AttentionShortcutSettingsRepository> =
            Arc::new(FileAttentionShortcutSettingsRepository::new(config_dir.clone()));
        let provider_usage_collector: Arc<dyn ProviderUsageCollectorPort> = Arc::new(
            DetectedCliProviderUsageCollector::new(Arc::clone(&agents), Arc::clone(&clock)),
        );
        Ok(Self {
            agents,
            agent_store,
            agent_profiles,
            project_agent_overrides,
            provider_model_catalog,
            canonical_rules,
            projects,
            workspace: Arc::new(LocalProjectWorkspace),
            environment: Arc::clone(&environment),
            workspace_inspector: Arc::clone(&workspace_inspector),
            project_initializer: Arc::new(FsProjectInitializer::new(Arc::clone(
                &git_workspace_inspector,
            ))),
            git_repository_cloner: Arc::new(CliGitRepositoryCloner),
            git_workspace_inspector,
            orch_project_config_reader: Arc::clone(&orch_project_config_reader),
            orch_project_git_policy_writer: Arc::new(FsOrchProjectGitPolicyWriter),
            boards,
            label_groups,
            card_spec_scaffolder,
            card_artifacts,
            card_review_reports,
            card_review_checks,
            card_review_git_diff,
            card_rollouts,
            agent_run_executor,
            agent_run_registry,
            git: Arc::new(CliGitRepository),
            pty: Arc::new(PortablePtyRunner::new()) as Arc<dyn PtyRunner>,
            terminal_sessions: Arc::new(InMemoryTerminalSessionStore::new())
                as Arc<dyn TerminalSessionStore>,
            journal_entries,
            clock,
            sprints,
            adrs,
            rules,
            memories,
            rag,
            rag_index,
            standalone_rag_workspace,
            mcp_servers,
            mcp_probe,
            mcp_catalog,
            mcp_checks,
            mcp_sessions,
            mcp_sign_in,
            mcp_rag_exposure,
            approvals,
            agent_questions,
            worktrees,
            worktree_specs,
            worktree_git,
            worktree_git_sync,
            additional_roots,
            app_settings,
            stage_agents,
            skills,
            global_skills,
            cwd_resolver,
            session_metrics,
            read_model_index,
            device_registry,
            device_entropy,
            bearer_token_hasher,
            push_subscriptions,
            attention_acks,
            project_file_lister,
            project_file_reader,
            agent_sessions,
            agent_session_turn_runner,
            interactive_approvals,
            session_permission_grants,
            secret_store,
            secret_metadata,
            spec_kit_store,
            session_checkpoints,
            side_chat,
            session_behavior,
            session_git_snapshot,
            verification_gates,
            verification_runs,
            verification_runner,
            stage_hooks,
            stage_hook_executions,
            stage_hook_runner,
            usage_privacy_settings,
            vault_secret_redaction,
            config_disk_usage,
            provider_usage_collector,
            config_dir,
            event_triggers,
            scheduled_routines,
            automation_runs,
            automation_action_executor,
            attention_shortcut_settings,
        })
    }

    /// Agent registry port.
    #[must_use]
    pub fn agents(&self) -> &dyn AgentRegistry {
        self.agents.as_ref()
    }

    /// Cached installed agents snapshot store.
    #[must_use]
    pub fn agent_store(&self) -> &dyn InstalledAgentsStore {
        self.agent_store.as_ref()
    }

    /// Global agent profile repository.
    #[must_use]
    pub fn agent_profiles(&self) -> &dyn AgentProfileRepository {
        self.agent_profiles.as_ref()
    }

    /// Per-project agent override store.
    #[must_use]
    pub fn project_agent_overrides(&self) -> &dyn ProjectAgentOverrideStore {
        self.project_agent_overrides.as_ref()
    }

    /// Provider model catalog port.
    #[must_use]
    pub fn provider_model_catalog(&self) -> &dyn ProviderModelCatalogPort {
        self.provider_model_catalog.as_ref()
    }

    /// Canonical project rules loader for steering sync.
    #[must_use]
    pub fn canonical_rules(&self) -> &dyn CanonicalRulesLoader {
        self.canonical_rules.as_ref()
    }

    /// Project repository port.
    #[must_use]
    pub fn projects(&self) -> &dyn ProjectRepository {
        self.projects.as_ref()
    }

    /// Shared project repository handle for parallel hub assembly.
    #[must_use]
    pub fn projects_arc(&self) -> Arc<dyn ProjectRepository> {
        Arc::clone(&self.projects)
    }

    /// Project workspace checks.
    #[must_use]
    pub fn workspace(&self) -> &dyn ProjectWorkspace {
        self.workspace.as_ref()
    }

    /// Host environment probe for doctor.
    #[must_use]
    pub fn environment(&self) -> &dyn EnvironmentProbe {
        self.environment.as_ref()
    }

    /// Read-only workspace inspector.
    #[must_use]
    pub fn workspace_inspector(&self) -> &dyn WorkspaceInspector {
        self.workspace_inspector.as_ref()
    }

    /// Shared workspace inspector handle for parallel hub assembly.
    #[must_use]
    pub fn workspace_inspector_arc(&self) -> Arc<dyn WorkspaceInspector> {
        Arc::clone(&self.workspace_inspector)
    }

    /// Project workspace initializer.
    #[must_use]
    pub fn project_initializer(&self) -> &dyn ProjectInitializer {
        self.project_initializer.as_ref()
    }

    /// GitHub repository cloner.
    #[must_use]
    pub fn git_repository_cloner(&self) -> &dyn GitRepositoryCloner {
        self.git_repository_cloner.as_ref()
    }

    /// Board repository port.
    #[must_use]
    pub fn boards(&self) -> &dyn BoardRepository {
        self.boards.as_ref()
    }

    /// Delivery label taxonomy repository.
    #[must_use]
    pub fn label_groups(&self) -> &dyn LabelGroupRepository {
        self.label_groups.as_ref()
    }

    /// Verification gate configuration repository.
    #[must_use]
    pub fn verification_gates(&self) -> &dyn VerificationGateRepository {
        self.verification_gates.as_ref()
    }

    /// Verification gate run timeline repository.
    #[must_use]
    pub fn verification_runs(&self) -> &dyn VerificationRunRepository {
        self.verification_runs.as_ref()
    }

    /// Verification gate command runner.
    #[must_use]
    pub fn verification_runner(&self) -> &dyn VerificationRunnerPort {
        self.verification_runner.as_ref()
    }

    /// Stage hook configuration repository.
    #[must_use]
    pub fn stage_hooks(&self) -> &dyn StageHookRepository {
        self.stage_hooks.as_ref()
    }

    /// Stage hook execution history repository.
    #[must_use]
    pub fn stage_hook_executions(&self) -> &dyn StageHookExecutionRepository {
        self.stage_hook_executions.as_ref()
    }

    /// Stage hook command runner.
    #[must_use]
    pub fn stage_hook_runner(&self) -> &dyn StageHookRunnerPort {
        self.stage_hook_runner.as_ref()
    }

    /// Shared board repository handle for parallel hub assembly.
    #[must_use]
    pub fn boards_arc(&self) -> Arc<dyn BoardRepository> {
        Arc::clone(&self.boards)
    }

    /// Card spec scaffolding port.
    #[must_use]
    pub fn card_spec_scaffolder(&self) -> &dyn CardSpecScaffolder {
        self.card_spec_scaffolder.as_ref()
    }

    /// Card artifact read/write port.
    #[must_use]
    pub fn card_artifacts(&self) -> &dyn CardArtifactStore {
        self.card_artifacts.as_ref()
    }

    /// Guided review report persistence.
    #[must_use]
    pub fn card_review_reports(&self) -> &dyn CardReviewReportStore {
        self.card_review_reports.as_ref()
    }

    /// Guided review checks runner.
    #[must_use]
    pub fn card_review_checks(&self) -> &dyn CardReviewChecksRunner {
        self.card_review_checks.as_ref()
    }

    /// Guided review git diff collector.
    #[must_use]
    pub fn card_review_git_diff(&self) -> &dyn CardReviewGitDiff {
        self.card_review_git_diff.as_ref()
    }

    /// Card rollout persistence (`rollout.json`, release artifacts).
    #[must_use]
    pub fn card_rollouts(&self) -> &dyn CardRolloutStore {
        self.card_rollouts.as_ref()
    }

    /// Agent run executor port.
    #[must_use]
    pub fn agent_run_executor(&self) -> &dyn AgentRunExecutor {
        self.agent_run_executor.as_ref()
    }

    /// Agent run registry port.
    #[must_use]
    pub fn agent_run_registry(&self) -> &dyn AgentRunRegistry {
        self.agent_run_registry.as_ref()
    }

    /// Shared agent run registry handle for parallel hub assembly.
    #[must_use]
    pub fn agent_run_registry_arc(&self) -> Arc<dyn AgentRunRegistry> {
        Arc::clone(&self.agent_run_registry)
    }

    /// Git repository port.
    #[must_use]
    pub fn git(&self) -> &dyn GitRepository {
        self.git.as_ref()
    }

    /// Git workspace inspection for hub and doctor.
    #[must_use]
    pub fn git_workspace_inspector(&self) -> &dyn GitWorkspaceInspector {
        self.git_workspace_inspector.as_ref()
    }

    /// Shared git workspace inspector handle for parallel hub assembly.
    #[must_use]
    pub fn git_workspace_inspector_arc(&self) -> Arc<dyn GitWorkspaceInspector> {
        Arc::clone(&self.git_workspace_inspector)
    }

    /// `.orch-v3/project.toml` reader.
    #[must_use]
    pub fn orch_project_config_reader(&self) -> &dyn OrchProjectConfigReader {
        self.orch_project_config_reader.as_ref()
    }

    /// Shared orch config reader handle for parallel hub assembly.
    #[must_use]
    pub fn orch_project_config_reader_arc(&self) -> Arc<dyn OrchProjectConfigReader> {
        Arc::clone(&self.orch_project_config_reader)
    }

    /// `.orch-v3/project.toml` git policy writer.
    #[must_use]
    pub fn orch_project_git_policy_writer(&self) -> &dyn OrchProjectGitPolicyWriter {
        self.orch_project_git_policy_writer.as_ref()
    }

    /// PTY runner port.
    #[must_use]
    pub fn pty(&self) -> &dyn PtyRunner {
        self.pty.as_ref()
    }

    /// Shared PTY runner handle for background streaming tasks.
    #[must_use]
    pub fn pty_arc(&self) -> Arc<dyn PtyRunner> {
        Arc::clone(&self.pty)
    }

    /// Terminal session metadata store.
    #[must_use]
    pub fn terminal_sessions(&self) -> &dyn TerminalSessionStore {
        self.terminal_sessions.as_ref()
    }

    /// Journal persistence port.
    #[must_use]
    pub fn journal_entries(&self) -> &dyn JournalEntryRepository {
        self.journal_entries.as_ref()
    }

    /// Usage privacy settings repository.
    #[must_use]
    pub fn usage_privacy_settings(&self) -> &dyn UsagePrivacySettingsRepository {
        self.usage_privacy_settings.as_ref()
    }

    /// Vault literals for journal redaction.
    #[must_use]
    pub fn vault_secret_redaction(&self) -> &dyn VaultSecretRedactionSourcePort {
        self.vault_secret_redaction.as_ref()
    }

    /// Config directory disk usage probe.
    #[must_use]
    pub fn config_disk_usage(&self) -> &dyn ConfigDiskUsagePort {
        self.config_disk_usage.as_ref()
    }

    /// Provider quota collector port.
    #[must_use]
    pub fn provider_usage_collector(&self) -> &dyn ProviderUsageCollectorPort {
        self.provider_usage_collector.as_ref()
    }

    /// Clock port.
    #[must_use]
    pub fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    /// Sprint repository port.
    #[must_use]
    pub fn sprints(&self) -> &dyn SprintRepository {
        self.sprints.as_ref()
    }

    /// ADR repository port.
    #[must_use]
    pub fn adrs(&self) -> &dyn AdrRepository {
        self.adrs.as_ref()
    }

    /// Project rule repository port.
    #[must_use]
    pub fn rules(&self) -> &dyn ProjectRuleRepository {
        self.rules.as_ref()
    }

    /// Project memory repository port.
    #[must_use]
    pub fn memories(&self) -> &dyn MemoryRepository {
        self.memories.as_ref()
    }

    /// RAG configuration repository.
    #[must_use]
    pub fn rag(&self) -> &dyn RagRepository {
        self.rag.as_ref()
    }

    /// RAG FTS index port.
    #[must_use]
    pub fn rag_index(&self) -> &dyn RagIndexPort {
        self.rag_index.as_ref()
    }

    /// Standalone RAG project directory preparation.
    #[must_use]
    pub fn standalone_rag_workspace(&self) -> &dyn StandaloneRagProjectWorkspace {
        self.standalone_rag_workspace.as_ref()
    }

    /// MCP server definitions repository.
    #[must_use]
    pub fn mcp_servers(&self) -> &dyn McpServerRepository {
        self.mcp_servers.as_ref()
    }

    /// MCP transport probe port.
    #[must_use]
    pub fn mcp_probe(&self) -> &dyn McpProbePort {
        self.mcp_probe.as_ref()
    }

    /// Recommended MCP servers.
    #[must_use]
    pub fn mcp_catalog(&self) -> &dyn McpCatalog {
        self.mcp_catalog.as_ref()
    }

    /// What each MCP server answered on this machine.
    #[must_use]
    pub fn mcp_checks(&self) -> &dyn McpCheckRepository {
        self.mcp_checks.as_ref()
    }

    /// Who is signed in to each remote MCP server.
    #[must_use]
    pub fn mcp_sessions(&self) -> &dyn McpSessions {
        self.mcp_sessions.as_ref()
    }

    /// Browser sign-in to remote MCP servers.
    #[must_use]
    pub fn mcp_sign_in(&self) -> &dyn McpSignInFlow {
        self.mcp_sign_in.as_ref()
    }

    /// Finds the MCP server a request is about.
    #[must_use]
    pub fn mcp_locator(&self) -> McpServerLocator<'_> {
        McpServerLocator::new(self.projects(), self.mcp_servers())
    }

    /// Credentials typed for MCP servers.
    #[must_use]
    pub fn mcp_vault(&self) -> McpCredentialVault<'_> {
        McpCredentialVault::new(self.secret_store(), self.secret_metadata(), self.clock())
    }

    /// Puts credentials and sign-ins in MCP connections.
    #[must_use]
    pub fn mcp_resolver(&self) -> McpTransportResolver<'_> {
        McpTransportResolver::new(self.secret_store(), self.secret_metadata(), self.mcp_sessions())
    }

    /// Gathers the MCP servers of an agent run.
    #[must_use]
    pub fn connect_mcp_servers(&self) -> ConnectMcpServersHandler<'_> {
        ConnectMcpServersHandler::new(self.mcp_servers(), self.mcp_checks(), self.mcp_resolver())
    }

    /// MCP RAG exposure policy repository.
    #[must_use]
    pub fn mcp_rag_exposure(&self) -> &dyn McpRagExposureRepository {
        self.mcp_rag_exposure.as_ref()
    }

    /// Approval requests repository.
    #[must_use]
    pub fn approvals(&self) -> &dyn ApprovalRepository {
        self.approvals.as_ref()
    }

    /// Agent question repository.
    #[must_use]
    pub fn agent_questions(&self) -> &dyn AgentQuestionRepository {
        self.agent_questions.as_ref()
    }

    /// Card worktree metadata repository.
    #[must_use]
    pub fn worktrees(&self) -> &dyn WorktreeMetadataRepository {
        self.worktrees.as_ref()
    }

    /// Git worktree operations port.
    #[must_use]
    pub fn worktree_git(&self) -> &dyn CardWorktreeGit {
        self.worktree_git.as_ref()
    }

    /// Lazy/materialized worktree spec repository.
    #[must_use]
    pub fn worktree_specs(&self) -> &dyn CardWorktreeSpecRepository {
        self.worktree_specs.as_ref()
    }

    /// Git sync / drift / rebase helpers for card worktrees.
    #[must_use]
    pub fn worktree_git_sync(&self) -> &dyn CardWorktreeGitSync {
        self.worktree_git_sync.as_ref()
    }

    /// Additional workspace roots repository.
    #[must_use]
    pub fn additional_roots(&self) -> &dyn AdditionalRootRepository {
        self.additional_roots.as_ref()
    }

    /// App settings repository.
    #[must_use]
    pub fn app_settings(&self) -> &dyn AppSettingsRepository {
        self.app_settings.as_ref()
    }

    /// Reader of what decides the agent of each stage.
    #[must_use]
    pub fn stage_agent_reader(&self) -> StageAgentReader<'_> {
        StageAgentReader {
            projects: self.projects(),
            profiles: self.agent_profiles(),
            overrides: self.project_agent_overrides(),
            stage_agents: self.stage_agents.as_ref(),
        }
    }

    /// Project skills repository.
    #[must_use]
    pub fn skills(&self) -> &dyn SkillRepository {
        self.skills.as_ref()
    }

    /// Global skills repository (`~/.orch-v3/skills`).
    #[must_use]
    pub fn global_skills(&self) -> &dyn GlobalSkillRepository {
        self.global_skills.as_ref()
    }

    /// Terminal working-directory resolver.
    #[must_use]
    pub fn cwd_resolver(&self) -> &dyn ShellWorkingDirectoryResolver {
        self.cwd_resolver.as_ref()
    }

    /// Session metrics repository.
    #[must_use]
    pub fn session_metrics(&self) -> &dyn SessionMetricRepository {
        self.session_metrics.as_ref()
    }

    /// Workspace SQLite read-model index.
    #[must_use]
    pub fn read_model_index(&self) -> &dyn ReadModelIndex {
        self.read_model_index.as_ref()
    }

    /// Paired device registry.
    #[must_use]
    pub fn device_registry(&self) -> &dyn DeviceRegistry {
        self.device_registry.as_ref()
    }

    /// Cryptographic id/token generator for devices and push subscriptions.
    #[must_use]
    pub fn device_entropy(&self) -> &dyn DeviceEntropy {
        self.device_entropy.as_ref()
    }

    /// Bearer token hasher and verifier.
    #[must_use]
    pub fn bearer_token_hasher(&self) -> &dyn BearerTokenHasher {
        self.bearer_token_hasher.as_ref()
    }

    /// Web push subscription store.
    #[must_use]
    pub fn push_subscriptions(&self) -> &dyn PushSubscriptionRepository {
        self.push_subscriptions.as_ref()
    }

    /// Attention feed acknowledgement store.
    #[must_use]
    pub fn attention_acks(&self) -> &dyn AttentionAcknowledgementRepository {
        self.attention_acks.as_ref()
    }

    /// Project file directory lister.
    #[must_use]
    pub fn project_file_lister(&self) -> &dyn ProjectFileLister {
        self.project_file_lister.as_ref()
    }

    /// Project file preview reader.
    #[must_use]
    pub fn project_file_reader(&self) -> &dyn ProjectFileReader {
        self.project_file_reader.as_ref()
    }

    /// Free-form agent session persistence.
    #[must_use]
    pub fn agent_sessions(&self) -> &dyn AgentSessionRepository {
        self.agent_sessions.as_ref()
    }

    /// Free-form agent session CLI runner.
    #[must_use]
    pub fn agent_session_turn_runner(&self) -> &dyn AgentSessionTurnRunner {
        self.agent_session_turn_runner.as_ref()
    }

    /// Interactive permission approval repository (PR-02).
    #[must_use]
    pub fn interactive_approvals(&self) -> &dyn InteractiveApprovalRepository {
        self.interactive_approvals.as_ref()
    }

    /// Session-scoped permission grants (PR-02).
    #[must_use]
    pub fn session_permission_grants(&self) -> &dyn SessionPermissionGrantStore {
        self.session_permission_grants.as_ref()
    }

    /// OS vault secret byte store (PR-02).
    #[must_use]
    pub fn secret_store(&self) -> &dyn SecretStorePort {
        self.secret_store.as_ref()
    }

    /// Vault metadata repository for hub counts and UI (PR-02).
    #[must_use]
    pub fn secret_metadata(&self) -> &dyn SecretMetadataRepository {
        self.secret_metadata.as_ref()
    }

    /// Shared vault metadata handle for parallel hub assembly.
    #[must_use]
    pub fn secret_metadata_arc(&self) -> Arc<dyn SecretMetadataRepository> {
        Arc::clone(&self.secret_metadata)
    }

    /// Spec-kit artifact store for card workspaces.
    #[must_use]
    pub fn spec_kit_store(&self) -> &dyn SpecKitStore {
        self.spec_kit_store.as_ref()
    }

    /// Session checkpoint persistence.
    #[must_use]
    pub fn session_checkpoints(&self) -> &dyn SessionCheckpointRepository {
        self.session_checkpoints.as_ref()
    }

    /// Side chat message store.
    #[must_use]
    pub fn side_chat(&self) -> &dyn SideChatRepository {
        self.side_chat.as_ref()
    }

    /// Per-session watchdog behavior store.
    #[must_use]
    pub fn session_behavior(&self) -> &dyn SessionBehaviorRepository {
        self.session_behavior.as_ref()
    }

    /// Git snapshot adapter for session rewind.
    #[must_use]
    pub fn session_git_snapshot(&self) -> &dyn SessionGitSnapshot {
        self.session_git_snapshot.as_ref()
    }

    /// Attention feed aggregator across projects.
    #[must_use]
    pub fn list_attention_feed_handler(&self) -> ListAttentionFeedHandler<'_> {
        ListAttentionFeedHandler::new(
            self.projects(),
            self.boards(),
            self.approvals(),
            self.agent_questions(),
            self.evaluate_card_gates_handler(),
            self.attention_acks(),
            self.clock(),
        )
    }

    /// Project-scoped attention queue for the active workspace.
    #[must_use]
    pub fn list_project_attention_items_handler(&self) -> ListProjectAttentionItemsHandler<'_> {
        ListProjectAttentionItemsHandler::from_dependencies(ListProjectAttentionItemsDependencies {
            projects: self.projects(),
            boards: self.boards(),
            situations: self.card_situations(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
            acknowledgements: self.attention_acks(),
            clock: self.clock(),
        })
    }

    /// Gate evaluation handler wired with flow dependencies.
    #[must_use]
    pub fn evaluate_card_gates_handler(&self) -> EvaluateCardGatesHandler<'_> {
        EvaluateCardGatesHandler::new(
            self.projects(),
            self.boards(),
            self.approvals(),
            self.agent_questions(),
            self.worktrees(),
            self.worktree_git(),
            self.canonical_rules(),
        )
    }

    /// Reader of what is going on around the cards.
    #[must_use]
    pub fn card_situations(&self) -> CardSituationReader<'_> {
        CardSituationReader {
            artifacts: self.card_artifacts(),
            reports: self.card_review_reports(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
        }
    }

    /// Orch Studio config directory root.
    #[must_use]
    pub fn config_dir(&self) -> &std::path::Path {
        &self.config_dir
    }

    /// Event trigger configuration repository.
    #[must_use]
    pub fn event_triggers(&self) -> &dyn EventTriggerRepository {
        self.event_triggers.as_ref()
    }

    /// Scheduled routine configuration repository.
    #[must_use]
    pub fn scheduled_routines(&self) -> &dyn ScheduledRoutineRepository {
        self.scheduled_routines.as_ref()
    }

    /// Automation run history repository.
    #[must_use]
    pub fn automation_runs(&self) -> &dyn AutomationRunRepository {
        self.automation_runs.as_ref()
    }

    /// Runs automation side effects (doctor, gates, commands).
    #[must_use]
    pub fn automation_action_executor(&self) -> &dyn AutomationActionExecutor {
        self.automation_action_executor.as_ref()
    }

    /// Attention notification and keyboard shortcut preferences.
    #[must_use]
    pub fn attention_shortcut_settings(&self) -> &dyn AttentionShortcutSettingsRepository {
        self.attention_shortcut_settings.as_ref()
    }

    /// Pre-wired handler that records automation runs and journal rows.
    #[must_use]
    pub fn execute_automation_action_handler(&self) -> ExecuteAutomationActionHandler<'_> {
        ExecuteAutomationActionHandler::new(
            self.automation_action_executor(),
            self.automation_runs(),
            self.journal_entries(),
            self.usage_privacy_settings(),
            self.vault_secret_redaction(),
            self.clock(),
        )
    }
}
