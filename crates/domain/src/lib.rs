#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Pure domain model for Code Studio (zero I/O).

pub mod activity;
pub mod agent;
pub mod agent_output;
pub mod agent_profile;
pub mod agent_run;
pub mod agent_session;
pub mod agent_update;
pub mod api_access;
pub mod automations;
pub mod board;
pub mod copy_merge;
pub mod devices;
pub mod doctor;
pub mod flow;
pub mod git;
pub mod initiative;
pub mod issue;
pub mod journal;
pub mod knowledge;
pub mod mcp;
/// Merge requests of the project.
pub mod merge_request;
pub mod notifications;
pub mod permissions;
pub mod project;
pub mod project_action;
pub mod project_files;
pub mod quality;
pub mod read_model;
pub mod registry;
pub mod request_queue;
pub mod sdd;
pub mod settings;
pub mod skills;
pub mod sprints;
pub mod stage_hook;
pub mod system;
pub mod terminal;
pub mod usage;
pub mod vault;
pub mod verification;
pub mod workspace;
pub mod worktree;

pub use activity::{ActivityEventId, ActivityEventKind};
pub use agent::{
    AgentCapabilities, AgentCapabilityProfile, AgentHookEntry, AgentKind, AgentKindSlug,
    AgentRuleSyncEntry, CanonicalProjectRules, CapabilitySource, DetectedAgent, HookInstallReport,
    InstalledAgentsSnapshot, InstalledHookAction, InstalledHookFile, RuleSyncReport,
    SyncedRuleAction, SyncedRuleFile,
};
pub use agent_output::{
    AgentAsk, AgentItem, AgentItemKind, AgentItemState, AgentOutputChange, AgentOutputLog,
    AgentOutputUpdate, AgentRequest, AgentRequestAnswer, AgentRequestError, AgentUsage,
    AskedOption, AskedQuestion, ContextWindow, DiffLine, DiffLineKind, FileChange, FileChangeKind,
    PlanStep, PlanStepState, QuestionAnswer, RunAllowance, UsageCoverage, UsageLimit,
};
pub use agent_profile::{
    AgentExecutionSettings, AgentProfile, AgentProfileError, AgentProfileId, AgentProfileParams,
    AgentProfileSlug, EffectiveAgentProfile, EffectiveProfileSource, ModelEntry, ModelId,
    PermissionCeiling, ProjectAgentOverride, ProviderModelCatalog, ReasoningEffort, SkillsTooLong,
    StageAgent, StageAgentChoice, StageAgentError, StageAgentOrigin, StageAgents,
    builtin_agent_profiles, resolve_effective_agent_profile, resolve_stage_agent,
};
pub use agent_run::{
    AgentMemory, AgentRunEvent, AgentRunFailure, AgentRunId, AgentRunOwner, AgentRunRecord,
    AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentTask, InvalidAgentRunId,
    PlanReminder, ResumedSession, SessionAsk, TaskImage,
};
pub use agent_session::{
    AgentSession, AgentSessionCreateParams, AgentSessionError, AgentSessionId, AgentSessionMessage,
    AgentSessionMessageRole, AgentSessionRecord, AgentSessionStatus, CliSession, HAND_OFF_REQUEST,
    ImageKind, MessageAttachment, QueuedMessage, RewindFileChange, RewindMode, RewindPreview,
    SessionCheckpoint, SessionCheckpointId, SessionCopy, SideChat, SideChatId, SideChatMessage,
    TextOrigin, session_turn_prompt,
};
pub use agent_update::{
    AgentDistribution, AgentInstaller, AgentUpdate, AgentUpdateCommand, AgentUpdateFailure,
    AgentUpdateState, LatestVersionSource, OwnUpdater, VersionStanding, version_in,
};
pub use api_access::{
    ApiAccessDenial, ApiAccessPolicy, ApiExposure, ApiSessionToken, InvalidApiSessionToken,
    InvalidTrustedOrigin, RequestSource, TrustedOrigin,
};
pub use automations::{
    AutomationActionKind, AutomationError, AutomationEventKind, AutomationRun,
    AutomationRunCreateParams, AutomationRunId, AutomationRunStatus, AutomationSourceKind,
    CronExpression, CronFields, EventTrigger, EventTriggerCreateParams, EventTriggerId,
    ScheduledRoutine, ScheduledRoutineCreateParams, ScheduledRoutineId,
};
pub use board::{
    ApprovedHumanGates, ArchitecturalLayer, AutoFixLoopState, Board, BoardColumn,
    BoardColumnProjection, Card, CardArtifactPresence, CardChecksPlannerSnapshot, CardFollowUp,
    CardHumanId, CardId, CardLabel, CardLabelId, CardPipeline, CardPipelineStep,
    CardReconciliationInput, CardReconciliationPlanner, CardReviewNote, CardReviewPlannerSnapshot,
    CardReviewReport, CardRolloutPlannerSnapshot, CardRolloutRecord, CardSignals, CardSize,
    CardStage, CardStageProgress, CardStageView, CodeReview, CreateCardParams, DeploymentStatus,
    FileLayerDiffSummary, HumanGate, LabelGroup, LabelGroupId, NeedsYouReason, NextCardActivity,
    PipelineAttempt, PipelineRun, PipelineStep, PipelineStepStatus, RestoreCardParams,
    ReviewFinding, ReviewFindingSeverity, ReviewVerdict, RolloutDeployment, RolloutDeploymentPatch,
    RolloutEnvironment, RolloutPercentage, RolloutPipelineUrl, RolloutValidationItem, TestLevel,
    TestLevelResult, ValidationCheckKind, ValidationCheckStatus,
    bootstrap_rollout_validation_items, canonical_spec_dir, card_prefix_of, next_card_human_id,
    project_board_column, project_card_pipeline, project_card_stages,
};
pub use copy_merge::{
    ConflictedFile, FileConflict, MERGE_BLOCK, MergeAnswer, MergeChoice, MergeConflict,
    MergeProposal, MergeQuestion, MergeSide, MergeWork, TextPiece, merge_question, merged_text,
};
pub use devices::{DeviceError, DeviceId, DeviceRecord, PairingChallenge};
pub use doctor::{
    CheckCategory, CheckId, CheckRemedy, CheckSeverity, DoctorCheck, DoctorError, DoctorReport,
    HealthStatus, ProjectDoctorLevel, ProjectDoctorSummary,
};
pub use flow::{
    AgentQuestion, AgentQuestionChoice, AgentQuestionId, AgentQuestionRecord, AgentQuestionStatus,
    ApprovalId, ApprovalRequest, ApprovalRequestRecord, ApprovalScope, ApprovalStatus,
    CardGateContext, FlowError, FlowGate, GateEvaluation, GuardrailCheck, GuardrailCheckId,
    GuardrailVerdict, WorktreeGateStatus, evaluate_flow_gates,
};
pub use git::{
    CardGitArea, CardGitCommit, CardGitDiff, CardGitFile, CardGitPath, CardGitPullRequest,
    CardGitStatus, CardGitStatusParts, CommitMessage, GitBranchCatalog, GitBranchName,
    GitChangedFile, GitError, GitFileChangeKind, GitStatus, GitWorkspaceInspection,
    GitWorkspaceInspectionParts, require_discard_confirm, require_force_push_confirm,
    suggest_default_base_branch,
};
pub use initiative::{
    ChangesetEntry, ChangesetEntryRestore, ChildCard, ChildCardRestore, ChildCardStatus,
    ContractCheck, ContractCheckKind, ContractKind, ExecutionPlan, Initiative, InitiativeError,
    InitiativeId, InitiativeNote, InitiativeRestore, InitiativeStatus, InitiativeTitle,
    LinkedChangeset, PlanNode, SagaStep, SharedContract, checks_passed, saga_rollback, wave_of,
    waves_of,
};
pub use issue::{
    CardIssue, Issue, IssueAttachment, IssueChange, IssueComment, IssueError, IssueFilters,
    IssueOption, IssuePerson, IssueSearch, IssueSource, IssueState, IssueStateChoice, IssueSummary,
    IssueText, TrackedProject, TrackerAddress,
};
pub use journal::{
    ActivityText, JournalActorKind, JournalEntry, JournalEntryId, JournalEntryRecord,
    JournalEntryStatus, JournalError, JournalSortOrder, JournalSource, JournalTelemetryBucket,
    JournalTelemetrySummary, SECRET_REDACTION_MIN_LEN, SecretRedactionPattern, SecretRedactor,
    UsageWindow, micros_to_usd, usd_to_micros,
};
pub use knowledge::{
    Adr, AdrId, AdrStatus, DocumentSources, KnowledgeError, KnowledgeHit, KnowledgePiece,
    KnowledgeSource, LEARNED_BLOCK, LearnMode, Memory, MemoryChoices, MemoryId, MemoryKind,
    MemoryOwner, MemoryProposal, MemoryUse, OTHER_WORDS_BLOCK, ProjectRule, RecalledPiece, RuleId,
    RuleScope, RuleSeverity, SearchWords, Spread, SubjectReader, UnansweredSearch,
    holds_credential, learning_request, other_words_request, recalled_text, split_document,
};
pub use mcp::{
    ConnectedMcpServer, McpCatalogEntry, McpCatalogInput, McpCatalogSignIn, McpCheck, McpError,
    McpKnowledgeExposure, McpProbeFailure, McpProbeResult, McpPublisher, McpRegistryInput,
    McpRegistryOption, McpRegistryServer, McpRegistrySource, McpServerConfig, McpServerId,
    McpServerScope, McpServerStatus, McpSignInProgress, McpSignInSession, McpSignInState,
    McpToolAccess, McpToolPolicy, McpToolSummary, McpTransport, mcp_server_owns_secret,
    mcp_server_secret, names_a_secret, plain_secret_entry, select_mcp_servers,
};
pub use merge_request::{
    Approvals, CodeHost, DiffHunkLine, FailedJob, FileDiff, HostPerson, HostedProject,
    MergeRequest, MergeRequestActivity, MergeRequestCode, MergeRequestCommit, MergeRequestError,
    MergeRequestReviewer, MergeRequestSearch, MergeRequestState, MergeRequestSummary,
    MergeRequestView, NewMergeRequest, OutgoingFile, OutgoingFileKind, Pipeline, PipelineState,
    ReviewNote, ReviewThread, ThreadPlace,
};
pub use notifications::{
    AttentionItem, AttentionItemId, AttentionItemParams, AttentionKind, AttentionSeverity,
    AttentionTarget, NotificationError,
};
pub use permissions::{
    InteractiveApprovalDecision, InteractiveApprovalId, InteractiveApprovalRecord,
    InteractiveApprovalRequest, InteractiveApprovalStatus, PermissionEvaluation, PermissionMode,
    PermissionsError, RequestedAction, RequestedActionKind, evaluate_permission,
};
pub use project::{
    AdditionalRoot, AdditionalRootId, ConstitutionSource, DetectedStack, DisplayName, GitChoices,
    GitHubRepoRef, InitProjectRequest, NewProjectDefaults, OverlayMode, PROJECT_DIR, Project,
    ProjectAnalysis, ProjectCatalogFields, ProjectColor, ProjectError, ProjectGitPolicy,
    ProjectHealthStatus, ProjectHubEntry, ProjectHubEntryParts, ProjectHubOperationalCounts,
    ProjectIcon, ProjectIconImage, ProjectIconText, ProjectId, ProjectInitResult, ProjectPath,
    ProjectSetupLabel, SpecKitPresence, WorkspaceLayout, WorkspaceOverlay, WorkspacePath,
    resolve_git_policy,
};
pub use project_action::{
    ActionIcon, ActionOwner, ProjectAction, ProjectActionError, ProjectActionId,
    ProjectActionParams,
};
pub use project_files::{ProjectFileEntry, ProjectFileError, ProjectFilePreview, may_have_secret};
pub use quality::{
    AgentKindBreakdown, CardQualitySummary, MetricGateVerdict, ProjectQualitySummary, QualityError,
    SessionMetricDraft, SessionMetricId, SessionMetricRecord,
};
pub use read_model::{ReadModelError, ReadModelStatus, SearchHitKind, WorkspaceSearchHit};
pub use registry::{
    CacheUsage, ChangeKind, CommitSha, ContentHash, EffectiveItem, EffectiveSet, ExecutableChange,
    IncomingCommit, ItemKind, ItemOrigin, ItemPin, ItemResolution, ItemSlug, ItemVersion,
    LayeredItems, LockEntry, ProjectOverride, Registry, RegistryError, RegistryId, RegistryItem,
    RegistryLayer, RegistryLock, RegistryOverview, RegistryRef, RegistryRestore, RegistryStatus,
    RegistryUrl, SyncChange, SyncPreview, SyncPreviewDraft, executable_may_run, resolve_effective,
    trust_key_of,
};
pub use request_queue::{
    InvalidRequestQueueId, InvalidRequestQueueStatus, InvalidRequestWorkType, PLAN_QUEUE_PERCENT,
    QueuedAttachment, QueuedRequest, RequestQueueId, RequestQueueStatus, RequestWorkType,
    plan_is_above_queue,
};
pub use sdd::{
    CHECKLIST_PATH, ChecklistItem, SddError, SpecAnalyzeFinding, SpecAnalyzeReport,
    SpecAnalyzeSeverity, SpecArtifactEntry, SpecArtifactPath, SpecCheck, SpecCheckItem,
    SpecCheckLevel, SpecCheckReport, SpecChecks, TaskPrompt, TaskPromptDocuments, TaskPromptPart,
    TaskPromptPartKind, TasksMdSummary, TasksMdTaskItem, appended_tasks, compose_task_prompts,
    count_unresolved_clarifications, guidance_path_of, next_task_group, parse_checklist,
    parse_tasks_md, renewed_checklist, run_spec_analyze_gate, tick_checklist,
    toggle_tasks_md_checkbox,
};
pub use settings::{
    AppSettings, AttentionChoices, AttentionPreferences, CliHistoryPermission,
    ConversationDefaults, DEFAULT_QUOTA_POLL_INTERVAL_SECS, DeveloperProfile, LanguagePreference,
    SHORTCUT_ACTION_IDS, SeparateCopy, SettingsError, ShortcutOverrides, ThemePreference,
    UsagePrivacySettings,
};
pub use skills::{
    PluginsOff, Skill, SkillCatalog, SkillError, SkillOrigin, SkillPlace, SkillProblem, SkillSlug,
    UnreadableSkill,
};
pub use sprints::{
    Sprint, SprintCardLink, SprintError, SprintId, SprintReport, SprintScope, SprintStatus,
};
pub use stage_hook::{
    HookTiming, StageHook, StageHookCreateParams, StageHookError, StageHookExecution,
    StageHookExecutionCreateParams, StageHookId, pre_stage_transition_blocked,
};
pub use system::{CommandName, CommandState, SystemError};
pub use terminal::{
    CliProviderId, OpenTerminal, TerminalAction, TerminalError, TerminalPlace, TerminalScope,
    TerminalSession, TerminalSessionId, TerminalState,
};
pub use usage::{
    LimitWindow, LimitWindowKind, ModelPrice, ModelUsage, PlanLimits, PlanLimitsState,
    ProjectUsage, ProviderUsage, TokenCounts, UsageAmount, UsageBucket, UsageGap, UsageKinds,
    UsagePeriod, UsageRecord, UsageReport, UsageWork,
};
pub use vault::{
    SecretKey, SecretMetadata, SecretRef, SecretScope, SecretVaultError, VaultBackendKind,
    embedded_secret_ref,
};
pub use verification::{
    GateAttempt, GateOutcome, StopLimits, VerificationError, VerificationGate,
    VerificationGateCreateParams, VerificationGateId, VerificationRun, VerificationRunCreateParams,
    VerificationRunId, no_progress_detected, resolve_loop_outcome,
};
pub use workspace::{Workspace, WorkspaceError, WorkspaceId, WorkspaceName};
pub use worktree::{
    AssistedExitPlan, AssistedExitPlanSnapshot, BlockedReason, COPY_ON_WRITE_DIRS, CardWorktree,
    CardWorktreeSpec, CardWorktreeStatus, CardWorktreeStatusParts, CopyOnWriteClone,
    LazyCardWorktreeSpecInput, PreviewBaseBranchChange, RestoreCardWorktreeSpecInput,
    SyncWorktreeOutcome, WorktreeDriftSnapshot, WorktreeDriftStatus, WorktreeError,
    WorktreeOnCreate, WorktreeProjectSettings, WorktreeRemovalAsk, WorktreeRemovalChoice,
    WorktreeRemovalReason, card_worktree_relative_path, format_card_branch_name,
    format_card_branch_name_with_human, legacy_card_worktree_relative_path,
    resolve_card_base_branch,
};
