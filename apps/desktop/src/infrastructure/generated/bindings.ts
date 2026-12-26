// Orch API contract types (HTTP desktop transport).
// Regenerate from Rust specta export when IPC commands change.

export type AdrDto = {
	/**  Stable ADR id. */
	id: string,
	/**  Short title. */
	title: string,
	/**  Background context. */
	context: string,
	/**  Decision text. */
	decision: string,
	/**  Consequences text. */
	consequences: string,
	/**  Status token. */
	status: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number | null,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number | null,
};

/**  Capability flags for clients. */
export type AgentCapabilitiesDto = {
	/**  Hooks. */
	hooks: boolean,
	/**  Token streaming. */
	token_stream: boolean,
	/**  Terminal. */
	terminal: boolean,
	/**  Rule sync. */
	rule_sync: boolean,
	/**  MCP. */
	mcp: boolean,
	/**  Headless. */
	headless: boolean,
};

/**  Capability flags and probe metadata on the wire. */
export type AgentCapabilityProfileDto = AgentCapabilityProfileDto_Serialize | AgentCapabilityProfileDto_Deserialize;

/**  Capability flags and probe metadata on the wire. */
export type AgentCapabilityProfileDto_Deserialize = {
	/**  Capability flags. */
	capabilities: AgentCapabilitiesDto,
	/**  `probed` or `declared_fallback`. */
	source: string,
	/**  RFC3339 probe instant when source is probed. */
	probed_at?: string | null,
};

/**  Capability flags and probe metadata on the wire. */
export type AgentCapabilityProfileDto_Serialize = {
	/**  Capability flags. */
	capabilities: AgentCapabilitiesDto,
	/**  `probed` or `declared_fallback`. */
	source: string,
	/**  RFC3339 probe instant when source is probed. */
	probed_at: string | null,
};

/**  Per-agent hook slice in an install or status report. */
export type AgentHookEntryDto = {
	/**  Agent discriminator (for example `claude`, `gemini`). */
	kind: string,
	/**  Files changed for this agent during the operation. */
	files: InstalledHookFileDto[],
	/**  Whether Orch considers hooks installed for this agent. */
	installed: boolean,
	/**  Non-fatal errors collected while applying hooks. */
	errors: string[],
};

/**  Per-agent economics roll-up on the wire. */
export type AgentKindBreakdownDto = {
	/**  Agent kind slug. */
	agent_kind_slug: string,
	/**  Number of runs. */
	run_count: number | null,
	/**  Total tokens. */
	total_tokens: number | null,
	/**  Total USD cost. */
	total_cost_usd: number | null,
	/**  Gate pass count. */
	gate_pass_count: number | null,
};

/**  JSON-serializable DTO. */
export type AgentQuestionChoiceDto = {
	/**  `id` field. */
	id: string,
	/**  `label` field. */
	label: string,
};

/**  JSON-serializable DTO. */
export type AgentQuestionDto = AgentQuestionDto_Serialize | AgentQuestionDto_Deserialize;

/**  JSON-serializable DTO. */
export type AgentQuestionDto_Deserialize = {
	/**  `id` field. */
	id: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `prompt` field. */
	prompt: string,
	/**  `choices` field. */
	choices: AgentQuestionChoiceDto[],
	/**  `answer` field. */
	answer?: string | null,
	/**  `blocking` field. */
	blocking: boolean,
	/**  `status` field. */
	status: string,
	/**  `created_at_unix_ms` field. */
	created_at_unix_ms: number | null,
	/**  `updated_at_unix_ms` field. */
	updated_at_unix_ms: number | null,
};

/**  JSON-serializable DTO. */
export type AgentQuestionDto_Serialize = {
	/**  `id` field. */
	id: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `prompt` field. */
	prompt: string,
	/**  `choices` field. */
	choices: AgentQuestionChoiceDto[],
	/**  `answer` field. */
	answer: string | null,
	/**  `blocking` field. */
	blocking: boolean,
	/**  `status` field. */
	status: string,
	/**  `created_at_unix_ms` field. */
	created_at_unix_ms: number | null,
	/**  `updated_at_unix_ms` field. */
	updated_at_unix_ms: number | null,
};

/**  Provider-level sync row. */
export type AgentRuleSyncEntryDto = {
	/**  Agent kind slug. */
	kind: string,
	/**  Written files. */
	written: SyncedRuleFileDto[],
	/**  Unchanged files. */
	unchanged: SyncedRuleFileDto[],
	/**  Errors for this provider. */
	errors: string[],
};

export type AgentRunEventDto = { kind: "status_changed"; status: string } | { kind: "tool_use"; tool_name: string } | { kind: "output_chunk"; stream: string; text: string } | { kind: "metrics_updated"; input_tokens: number; output_tokens: number; estimated_cost_usd: number | null; current_task: string } | { kind: "completed" } | { kind: "failed"; message: string } | { kind: "stopped" };

export type AgentRunSnapshotDto = {
	id: string,
	card_id: string,
	phase: string,
	provider_slug: string,
	status: string,
	input_tokens: number,
	output_tokens: number,
	estimated_cost_usd: number | null,
	current_task: string,
	started_at_unix_ms: number,
};

/**  Payload for agent run events forwarded to the desktop shell. */
export type AgentRunStreamEventDto = {
	/**  Project scope. */
	project_id: string,
	/**  Card scope. */
	card_id: string,
	/**  Run identifier. */
	run_id: string,
	/**  Event body. */
	event: AgentRunEventDto,
};

/**  Agent session document exposed over HTTP / IPC. */
export type AgentSessionDto = {
	/**  Session id. */
	id: string,
	/**  Owning project id. */
	project_id: string,
	/**  Display title. */
	title: string,
	/**  Configured provider slug. */
	provider_slug: string,
	/**  Lifecycle status token. */
	status: string,
	/**  Conversation transcript. */
	messages: AgentSessionMessageDto[],
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number,
};

/**  One message in a free-form session. */
export type AgentSessionMessageDto = {
	/**  Role token (`user`, `assistant`, `system`). */
	role: string,
	/**  Message body. */
	content: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
};

/**  Emitted on the `agents:changed` channel. */
export type AgentsChangedEvent = {
	/**  RFC3339 instant of the new snapshot. */
	detected_at: string,
};

/**  JSON-serializable DTO. */
export type AnswerAgentQuestionBody = {
	/**  `answer` field. */
	answer: string,
};

/**  Machine-wide settings on the wire. */
export type AppSettingsDto = AppSettingsDto_Serialize | AppSettingsDto_Deserialize;

/**  Machine-wide settings on the wire. */
export type AppSettingsDto_Deserialize = {
	/**  Theme token. */
	theme: string,
	/**  Language token. */
	language: string,
	/**  Optional developer name. */
	developer_name?: string | null,
	/**  Optional developer email. */
	developer_email?: string | null,
	/**  Optional developer handle. */
	developer_handle?: string | null,
	/**  Optional global default agent slug. */
	global_agent_kind?: string | null,
	/**  Stage override slugs. */
	stage_agent_kinds: { [key in string]: string },
};

/**  Machine-wide settings on the wire. */
export type AppSettingsDto_Serialize = {
	/**  Theme token. */
	theme: string,
	/**  Language token. */
	language: string,
	/**  Optional developer name. */
	developer_name: string | null,
	/**  Optional developer email. */
	developer_email: string | null,
	/**  Optional developer handle. */
	developer_handle: string | null,
	/**  Optional global default agent slug. */
	global_agent_kind: string | null,
	/**  Stage override slugs. */
	stage_agent_kinds: { [key in string]: string },
};

/**  JSON-serializable DTO. */
export type ApprovalDto = ApprovalDto_Serialize | ApprovalDto_Deserialize;

/**  JSON-serializable DTO. */
export type ApprovalDto_Deserialize = {
	/**  `id` field. */
	id: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `scope_token` field. */
	scope_token: string,
	/**  `scope_label` field. */
	scope_label: string,
	/**  `status` field. */
	status: string,
	/**  `required` field. */
	required: boolean,
	/**  `requested_by` field. */
	requested_by: string,
	/**  `decided_by` field. */
	decided_by?: string | null,
	/**  `rationale` field. */
	rationale?: string | null,
	/**  `created_at_unix_ms` field. */
	created_at_unix_ms: number | null,
	/**  `updated_at_unix_ms` field. */
	updated_at_unix_ms: number | null,
};

/**  JSON-serializable DTO. */
export type ApprovalDto_Serialize = {
	/**  `id` field. */
	id: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `scope_token` field. */
	scope_token: string,
	/**  `scope_label` field. */
	scope_label: string,
	/**  `status` field. */
	status: string,
	/**  `required` field. */
	required: boolean,
	/**  `requested_by` field. */
	requested_by: string,
	/**  `decided_by` field. */
	decided_by: string | null,
	/**  `rationale` field. */
	rationale: string | null,
	/**  `created_at_unix_ms` field. */
	created_at_unix_ms: number | null,
	/**  `updated_at_unix_ms` field. */
	updated_at_unix_ms: number | null,
};

/**  Cross-project “needs you” item. */
export type AttentionItemDto = AttentionItemDto_Serialize | AttentionItemDto_Deserialize;

/**  Cross-project “needs you” item. */
export type AttentionItemDto_Deserialize = {
	/**  Stable feed row id. */
	id: string,
	/**  Project scope. */
	project_id: string,
	/**  Related card when applicable. */
	card_id?: string | null,
	/**  Attention kind token. */
	kind: string,
	/**  Relative urgency token. */
	severity: string,
	/**  Deep-link route in the desktop shell. */
	target_route: string,
	/**  Optional tab inside the destination view. */
	target_tab?: string | null,
	/**  Short title for UI. */
	title: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
	/**  Acknowledged at (Unix ms), when dismissed. */
	acknowledged_at_unix_ms?: number | null,
};

/**  Cross-project “needs you” item. */
export type AttentionItemDto_Serialize = {
	/**  Stable feed row id. */
	id: string,
	/**  Project scope. */
	project_id: string,
	/**  Related card when applicable. */
	card_id: string | null,
	/**  Attention kind token. */
	kind: string,
	/**  Relative urgency token. */
	severity: string,
	/**  Deep-link route in the desktop shell. */
	target_route: string,
	/**  Optional tab inside the destination view. */
	target_tab: string | null,
	/**  Short title for UI. */
	title: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
	/**  Acknowledged at (Unix ms), when dismissed. */
	acknowledged_at_unix_ms: number | null,
};

export type AutoFixLoopDto = AutoFixLoopDto_Serialize | AutoFixLoopDto_Deserialize;

export type AutoFixLoopDto_Deserialize = {
	iteration: number,
	max_iterations: number,
	last_trigger_reason?: string | null,
};

export type AutoFixLoopDto_Serialize = {
	iteration: number,
	max_iterations: number,
	last_trigger_reason: string | null,
};

/**  Kanban board on the wire. */
export type BoardDto = BoardDto_Serialize | BoardDto_Deserialize;

/**  Kanban board on the wire. */
export type BoardDto_Deserialize = {
	/**  Owning project id. */
	project_id: string,
	/**  Cards on the board. */
	cards: CardDto_Deserialize[],
};

/**  Kanban board on the wire. */
export type BoardDto_Serialize = {
	/**  Owning project id. */
	project_id: string,
	/**  Cards on the board. */
	cards: CardDto_Serialize[],
};

export type CardArtifactDto = {
	relative_path: string,
	content: string,
};

/**  Board card on the wire. */
export type CardDto = CardDto_Serialize | CardDto_Deserialize;

/**  Board card on the wire. */
export type CardDto_Deserialize = {
	/**  Stable card id. */
	id: string,
	/**  Card title. */
	title: string,
	/**  Optional description for guardrails and detail UI. */
	description: string,
	/**  Column status token. */
	status: string,
	/**  Delivery type token (`feature`, `bug`, `hotfix`). */
	card_type: string,
	/**  Scope token (`small`, `medium`, `large`). */
	card_size: string,
	/**  Current pipeline phase token. */
	phase: string,
	/**  Active phase tokens for this card's track. */
	active_phases: string[],
	/**  Linked sprint id when assigned. */
	sprint_id?: string | null,
	/**  Relative spec directory (`.orch-v3/specs/<id>`). */
	spec_dir: string,
	/**  Approved human gate tokens in pipeline order. */
	approved_gates: string[],
};

/**  Board card on the wire. */
export type CardDto_Serialize = {
	/**  Stable card id. */
	id: string,
	/**  Card title. */
	title: string,
	/**  Optional description for guardrails and detail UI. */
	description: string,
	/**  Column status token. */
	status: string,
	/**  Delivery type token (`feature`, `bug`, `hotfix`). */
	card_type: string,
	/**  Scope token (`small`, `medium`, `large`). */
	card_size: string,
	/**  Current pipeline phase token. */
	phase: string,
	/**  Active phase tokens for this card's track. */
	active_phases: string[],
	/**  Linked sprint id when assigned. */
	sprint_id?: string,
	/**  Relative spec directory (`.orch-v3/specs/<id>`). */
	spec_dir: string,
	/**  Approved human gate tokens in pipeline order. */
	approved_gates: string[],
};

/**  Card economics summary on the wire. */
export type CardQualitySummaryDto = {
	/**  Card id. */
	card_id: string,
	/**  Total runs. */
	total_runs: number | null,
	/**  Total tokens. */
	total_tokens: number | null,
	/**  Total USD cost. */
	total_cost_usd: number | null,
	/**  Gate pass rate between 0 and 1. */
	gate_pass_rate: number | null,
	/**  Per-agent breakdown. */
	by_agent_kind: AgentKindBreakdownDto[],
};

export type CardReconcileDto = CardReconcileDto_Serialize | CardReconcileDto_Deserialize;

export type CardReconcileDto_Deserialize = {
	phase: string,
	active_phases: string[],
	skipped_phases: string[],
	has_spec: boolean,
	has_plan: boolean,
	has_tasks: boolean,
	has_prompts: boolean,
	pending_gate?: string | null,
	next_activity: NextCardActivityDto,
};

export type CardReconcileDto_Serialize = {
	phase: string,
	active_phases: string[],
	skipped_phases: string[],
	has_spec: boolean,
	has_plan: boolean,
	has_tasks: boolean,
	has_prompts: boolean,
	pending_gate: string | null,
	next_activity: NextCardActivityDto,
};

export type CardReviewReportDto = CardReviewReportDto_Serialize | CardReviewReportDto_Deserialize;

export type CardReviewReportDto_Deserialize = {
	verdict: string,
	verdict_notes: string,
	findings: ReviewFindingDto_Deserialize[],
	test_results: TestLevelResultDto[],
	traceability: TraceabilityRowDto_Deserialize[],
	file_diffs: FileLayerDiffDto[],
	auto_fix: AutoFixLoopDto_Deserialize,
	tests_collected: boolean,
	scan_collected: boolean,
	gate4_approved: boolean,
	has_review_markdown: boolean,
	test_pass_rate: number | null,
	open_blockers: number,
	open_majors: number,
};

export type CardReviewReportDto_Serialize = {
	verdict: string,
	verdict_notes: string,
	findings: ReviewFindingDto_Serialize[],
	test_results: TestLevelResultDto[],
	traceability: TraceabilityRowDto_Serialize[],
	file_diffs: FileLayerDiffDto[],
	auto_fix: AutoFixLoopDto_Serialize,
	tests_collected: boolean,
	scan_collected: boolean,
	gate4_approved: boolean,
	has_review_markdown: boolean,
	test_pass_rate: number | null,
	open_blockers: number,
	open_majors: number,
};

/**  Rollout aggregate for a card. */
export type CardRolloutDto = CardRolloutDto_Serialize | CardRolloutDto_Deserialize;

/**  Rollout aggregate for a card. */
export type CardRolloutDto_Deserialize = {
	/**  Card id. */
	card_id: string,
	/**  Homolog deployment when recorded. */
	homolog?: RolloutDeploymentDto_Deserialize | null,
	/**  Production deployment when recorded. */
	production?: RolloutDeploymentDto_Deserialize | null,
	/**  Validation checklist rows. */
	validations: RolloutValidationItemDto[],
	/**  Whether release notes were generated. */
	release_notes_generated: boolean,
	/**  Whether postmortem was generated. */
	postmortem_generated: boolean,
	/**  Whether `release.md` exists. */
	has_release_markdown: boolean,
	/**  Whether `postmortem.md` exists. */
	has_postmortem_markdown: boolean,
	/**  Hotfix cards require postmortem on completion. */
	requires_postmortem: boolean,
};

/**  Rollout aggregate for a card. */
export type CardRolloutDto_Serialize = {
	/**  Card id. */
	card_id: string,
	/**  Homolog deployment when recorded. */
	homolog: RolloutDeploymentDto_Serialize | null,
	/**  Production deployment when recorded. */
	production: RolloutDeploymentDto_Serialize | null,
	/**  Validation checklist rows. */
	validations: RolloutValidationItemDto[],
	/**  Whether release notes were generated. */
	release_notes_generated: boolean,
	/**  Whether postmortem was generated. */
	postmortem_generated: boolean,
	/**  Whether `release.md` exists. */
	has_release_markdown: boolean,
	/**  Whether `postmortem.md` exists. */
	has_postmortem_markdown: boolean,
	/**  Hotfix cards require postmortem on completion. */
	requires_postmortem: boolean,
};

/**  Rollout mutation response (record only). */
export type CardRolloutRecordDto = CardRolloutRecordDto_Serialize | CardRolloutRecordDto_Deserialize;

/**  Rollout mutation response (record only). */
export type CardRolloutRecordDto_Deserialize = {
	/**  Updated rollout aggregate. */
	record: CardRolloutDto_Deserialize,
};

/**  Rollout mutation response (record only). */
export type CardRolloutRecordDto_Serialize = {
	/**  Updated rollout aggregate. */
	record: CardRolloutDto_Serialize,
};

/**  JSON-serializable DTO. */
export type CardWorktreeDto = {
	/**  `card_id` field. */
	card_id: string,
	/**  `branch` field. */
	branch: string,
	/**  `path` field. */
	path: string,
	/**  `head_commit` field. */
	head_commit: string,
	/**  `dirty` field. */
	dirty: boolean,
};

/**  Wire format for check category. */
export type CheckCategoryDto = 
/**  Toolchain probes. */
"toolchain" | 
/**  Git state. */
"git" | 
/**  Workspace layout. */
"workspace" | 
/**  Agent CLIs. */
"agents" | 
/**  Host environment. */
"environment";

/**  Wire format for check severity. */
export type CheckSeverityDto = 
/**  Passed. */
"pass" | 
/**  Warning. */
"warn" | 
/**  Failed. */
"fail";

/**  Response body for a successful GitHub clone. */
export type CloneGitHubProjectResultDto = CloneGitHubProjectResultDto_Serialize | CloneGitHubProjectResultDto_Deserialize;

/**  Response body for a successful GitHub clone. */
export type CloneGitHubProjectResultDto_Deserialize = {
	/**  Registered project. */
	project: ProjectDto_Deserialize,
	/**  Initialization summary when bootstrap ran. */
	init_result?: ProjectInitResultDto_Deserialize | null,
};

/**  Response body for a successful GitHub clone. */
export type CloneGitHubProjectResultDto_Serialize = {
	/**  Registered project. */
	project: ProjectDto_Serialize,
	/**  Initialization summary when bootstrap ran. */
	init_result?: ProjectInitResultDto_Serialize,
};

/**  Typed IPC command failures. */
export type CommandError = 
/**  Outbound port failure. */
{ Port: {
	/**  Human-readable message. */
	message: string,
} };

/**  Request body for completing a release. */
export type CompleteCardReleaseBody = CompleteCardReleaseBody_Serialize | CompleteCardReleaseBody_Deserialize;

/**  Request body for completing a release. */
export type CompleteCardReleaseBody_Deserialize = {
	/**  Hotfix postmortem summary (optional). */
	postmortem_summary?: string | null,
};

/**  Request body for completing a release. */
export type CompleteCardReleaseBody_Serialize = {
	/**  Hotfix postmortem summary (optional). */
	postmortem_summary: string | null,
};

/**  Complete release response. */
export type CompleteCardReleaseDto = CompleteCardReleaseDto_Serialize | CompleteCardReleaseDto_Deserialize;

/**  Complete release response. */
export type CompleteCardReleaseDto_Deserialize = {
	/**  Card now in `done` status. */
	card: CardDto_Deserialize,
	/**  Saved rollout record. */
	rollout: CardRolloutRecordDto_Deserialize,
};

/**  Complete release response. */
export type CompleteCardReleaseDto_Serialize = {
	/**  Card now in `done` status. */
	card: CardDto_Serialize,
	/**  Saved rollout record. */
	rollout: CardRolloutRecordDto_Serialize,
};

/**  Client metadata submitted to complete pairing. */
export type CompleteDevicePairingBody = {
	/**  Pairing code from the host. */
	code: string,
	/**  Device display name. */
	name: string,
	/**  Client platform token. */
	platform: string,
};

/**  New device plus one-time bearer secret. */
export type CompleteDevicePairingResultDto = CompleteDevicePairingResultDto_Serialize | CompleteDevicePairingResultDto_Deserialize;

/**  New device plus one-time bearer secret. */
export type CompleteDevicePairingResultDto_Deserialize = {
	/**  Registered device record. */
	device: DeviceRecordDto_Deserialize,
	/**  Plain bearer token (shown once). */
	bearer_token: string,
};

/**  New device plus one-time bearer secret. */
export type CompleteDevicePairingResultDto_Serialize = {
	/**  Registered device record. */
	device: DeviceRecordDto_Serialize,
	/**  Plain bearer token (shown once). */
	bearer_token: string,
};

/**  Request body to create a RAG-first project folder and register it. */
export type CreateStandaloneRagProjectInputDto = CreateStandaloneRagProjectInputDto_Serialize | CreateStandaloneRagProjectInputDto_Deserialize;

/**  Request body to create a RAG-first project folder and register it. */
export type CreateStandaloneRagProjectInputDto_Deserialize = {
	/**  Parent directory that will contain the new folder. */
	parent_path: string,
	/**  New directory name under `parent_path`. */
	folder_name: string,
	/**  Optional display label (defaults to `folder_name`). */
	display_name?: string | null,
	/**  Run `git init` when bootstrapping. */
	init_git: boolean,
};

/**  Request body to create a RAG-first project folder and register it. */
export type CreateStandaloneRagProjectInputDto_Serialize = {
	/**  Parent directory that will contain the new folder. */
	parent_path: string,
	/**  New directory name under `parent_path`. */
	folder_name: string,
	/**  Optional display label (defaults to `folder_name`). */
	display_name: string | null,
	/**  Run `git init` when bootstrapping. */
	init_git: boolean,
};

/**  Registered project with RAG pre-enabled. */
export type CreateStandaloneRagProjectResultDto = CreateStandaloneRagProjectResultDto_Serialize | CreateStandaloneRagProjectResultDto_Deserialize;

/**  Registered project with RAG pre-enabled. */
export type CreateStandaloneRagProjectResultDto_Deserialize = {
	/**  Newly registered project. */
	project: ProjectDto_Deserialize,
	/**  Persisted RAG configuration. */
	rag_config: RagConfigDto,
};

/**  Registered project with RAG pre-enabled. */
export type CreateStandaloneRagProjectResultDto_Serialize = {
	/**  Newly registered project. */
	project: ProjectDto_Serialize,
	/**  Persisted RAG configuration. */
	rag_config: RagConfigDto,
};

/**  JSON-serializable DTO. */
export type DecideApprovalBody = DecideApprovalBody_Serialize | DecideApprovalBody_Deserialize;

/**  JSON-serializable DTO. */
export type DecideApprovalBody_Deserialize = {
	/**  `decision` field. */
	decision: string,
	/**  `decided_by` field. */
	decided_by: string,
	/**  `rationale` field. */
	rationale?: string | null,
};

/**  JSON-serializable DTO. */
export type DecideApprovalBody_Serialize = {
	/**  `decision` field. */
	decision: string,
	/**  `decided_by` field. */
	decided_by: string,
	/**  `rationale` field. */
	rationale: string | null,
};

/**  Detected agent on the wire. */
export type DetectedAgentDto = DetectedAgentDto_Serialize | DetectedAgentDto_Deserialize;

/**  Detected agent on the wire. */
export type DetectedAgentDto_Deserialize = {
	/**  Kind slug. */
	kind: string,
	/**  Display label. */
	display_name: string,
	/**  Binary path when installed. */
	executable_path?: string | null,
	/**  Version label. */
	version?: string | null,
	/**  Installed flag. */
	installed: boolean,
	/**  Capability profile. */
	capability_profile: AgentCapabilityProfileDto_Deserialize,
};

/**  Detected agent on the wire. */
export type DetectedAgentDto_Serialize = {
	/**  Kind slug. */
	kind: string,
	/**  Display label. */
	display_name: string,
	/**  Binary path when installed. */
	executable_path: string | null,
	/**  Version label. */
	version: string | null,
	/**  Installed flag. */
	installed: boolean,
	/**  Capability profile. */
	capability_profile: AgentCapabilityProfileDto_Serialize,
};

/**  Detected stack on the wire. */
export type DetectedStackDto = {
	/**  Stable slug. */
	id: string,
	/**  Display label. */
	label: string,
	/**  Marker filename. */
	marker_file: string,
};

/**  Registered client device. */
export type DeviceRecordDto = DeviceRecordDto_Serialize | DeviceRecordDto_Deserialize;

/**  Registered client device. */
export type DeviceRecordDto_Deserialize = {
	/**  Stable device id. */
	id: string,
	/**  Human-readable label. */
	name: string,
	/**  OS or client platform token. */
	platform: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
	/**  Last authenticated request (Unix ms). */
	last_seen_at_unix_ms?: number | null,
	/**  Revoked at (Unix ms), when set. */
	revoked_at_unix_ms?: number | null,
};

/**  Registered client device. */
export type DeviceRecordDto_Serialize = {
	/**  Stable device id. */
	id: string,
	/**  Human-readable label. */
	name: string,
	/**  OS or client platform token. */
	platform: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
	/**  Last authenticated request (Unix ms). */
	last_seen_at_unix_ms: number | null,
	/**  Revoked at (Unix ms), when set. */
	revoked_at_unix_ms: number | null,
};

/**  Single doctor check on the wire. */
export type DoctorCheckDto = DoctorCheckDto_Serialize | DoctorCheckDto_Deserialize;

/**  Single doctor check on the wire. */
export type DoctorCheckDto_Deserialize = {
	/**  Check slug. */
	id: string,
	/**  Category grouping. */
	category: CheckCategoryDto,
	/**  Severity outcome. */
	severity: CheckSeverityDto,
	/**  i18n title key. */
	title_key: string,
	/**  Optional detail text. */
	detail?: string | null,
	/**  Optional secondary line (for example version or binary path). */
	subtitle?: string | null,
	/**  Optional remediation i18n key. */
	remediation_key?: string | null,
};

/**  Single doctor check on the wire. */
export type DoctorCheckDto_Serialize = {
	/**  Check slug. */
	id: string,
	/**  Category grouping. */
	category: CheckCategoryDto,
	/**  Severity outcome. */
	severity: CheckSeverityDto,
	/**  i18n title key. */
	title_key: string,
	/**  Optional detail text. */
	detail: string | null,
	/**  Optional secondary line (for example version or binary path). */
	subtitle: string | null,
	/**  Optional remediation i18n key. */
	remediation_key: string | null,
};

/**  Overall doctor health on the wire. */
export type DoctorHealthStatusDto = 
/**  All checks passed. */
"healthy" | 
/**  Warnings present. */
"degraded" | 
/**  Failures present. */
"unhealthy";

/**  Doctor report on the wire. */
export type DoctorReportDto = DoctorReportDto_Serialize | DoctorReportDto_Deserialize;

/**  Doctor report on the wire. */
export type DoctorReportDto_Deserialize = {
	/**  Scoped project id when project doctor ran. */
	project_id?: string | null,
	/**  Aggregate health. */
	overall_status: DoctorHealthStatusDto,
	/**  Pass count. */
	pass_count: number,
	/**  Warning count. */
	warn_count: number,
	/**  Failure count. */
	fail_count: number,
	/**  Individual checks. */
	checks: DoctorCheckDto_Deserialize[],
	/**  Checked at epoch milliseconds. */
	checked_at_epoch_ms: number | null,
};

/**  Doctor report on the wire. */
export type DoctorReportDto_Serialize = {
	/**  Scoped project id when project doctor ran. */
	project_id: string | null,
	/**  Aggregate health. */
	overall_status: DoctorHealthStatusDto,
	/**  Pass count. */
	pass_count: number,
	/**  Warning count. */
	warn_count: number,
	/**  Failure count. */
	fail_count: number,
	/**  Individual checks. */
	checks: DoctorCheckDto_Serialize[],
	/**  Checked at epoch milliseconds. */
	checked_at_epoch_ms: number | null,
};

export type FileLayerDiffDto = {
	path: string,
	layer: string,
	additions: number,
	deletions: number,
	diff_excerpt: string,
};

/**  JSON-serializable DTO. */
export type GateEvaluationDto = GateEvaluationDto_Serialize | GateEvaluationDto_Deserialize;

/**  JSON-serializable DTO. */
export type GateEvaluationDto_Deserialize = {
	/**  `gate` field. */
	gate: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `checks` field. */
	checks: GuardrailCheckDto_Deserialize[],
	/**  `allowed` field. */
	allowed: boolean,
	/**  `overall_verdict` field. */
	overall_verdict: string,
};

/**  JSON-serializable DTO. */
export type GateEvaluationDto_Serialize = {
	/**  `gate` field. */
	gate: string,
	/**  `card_id` field. */
	card_id: string,
	/**  `checks` field. */
	checks: GuardrailCheckDto_Serialize[],
	/**  `allowed` field. */
	allowed: boolean,
	/**  `overall_verdict` field. */
	overall_verdict: string,
};

/**  Changed file row on the wire. */
export type GitChangedFileDto = {
	/**  Repository-relative path. */
	path: string,
	/**  Normalized change kind token. */
	kind: string,
};

/**  Git status snapshot DTO. */
export type GitStatusDto = GitStatusDto_Serialize | GitStatusDto_Deserialize;

/**  Git status snapshot DTO. */
export type GitStatusDto_Deserialize = {
	/**  Current branch when in a repository. */
	branch?: string | null,
	/**  True when there are no pending changes. */
	is_clean: boolean,
	/**  Commits ahead of upstream. */
	ahead: number,
	/**  Commits behind upstream. */
	behind: number,
	/**  Changed files. */
	files: GitChangedFileDto[],
};

/**  Git status snapshot DTO. */
export type GitStatusDto_Serialize = {
	/**  Current branch when in a repository. */
	branch: string | null,
	/**  True when there are no pending changes. */
	is_clean: boolean,
	/**  Commits ahead of upstream. */
	ahead: number,
	/**  Commits behind upstream. */
	behind: number,
	/**  Changed files. */
	files: GitChangedFileDto[],
};

/**  JSON-serializable DTO. */
export type GuardrailCheckDto = GuardrailCheckDto_Serialize | GuardrailCheckDto_Deserialize;

/**  JSON-serializable DTO. */
export type GuardrailCheckDto_Deserialize = {
	/**  `id` field. */
	id: string,
	/**  `verdict` field. */
	verdict: string,
	/**  `message_code` field. */
	message_code: string,
	/**  `detail` field. */
	detail?: string | null,
};

/**  JSON-serializable DTO. */
export type GuardrailCheckDto_Serialize = {
	/**  `id` field. */
	id: string,
	/**  `verdict` field. */
	verdict: string,
	/**  `message_code` field. */
	message_code: string,
	/**  `detail` field. */
	detail: string | null,
};

/**  Health status enumeration on the wire. */
export type HealthStatusDto = 
/**  Healthy. */
"ok" | 
/**  Degraded. */
"degraded" | 
/**  Unhealthy. */
"unhealthy";

/**  Full hook install or inspect payload returned to clients. */
export type HookInstallReportDto = {
	/**  Project the operation targeted. */
	project_id: string,
	/**  One entry per supported agent kind. */
	entries: AgentHookEntryDto[],
};

/**  Detection snapshot for clients. */
export type InstalledAgentsSnapshotDto = InstalledAgentsSnapshotDto_Serialize | InstalledAgentsSnapshotDto_Deserialize;

/**  Detection snapshot for clients. */
export type InstalledAgentsSnapshotDto_Deserialize = {
	/**  RFC3339 detection instant. */
	detected_at: string,
	/**  Detected agents. */
	agents: DetectedAgentDto_Deserialize[],
};

/**  Detection snapshot for clients. */
export type InstalledAgentsSnapshotDto_Serialize = {
	/**  RFC3339 detection instant. */
	detected_at: string,
	/**  Detected agents. */
	agents: DetectedAgentDto_Serialize[],
};

/**  One managed file touched while syncing hooks for an agent. */
export type InstalledHookFileDto = {
	/**  Path relative to the project root. */
	relative_path: string,
	/**  Install lifecycle action (`add`, `update`, `remove`, …). */
	action: string,
};

/**  Journal row on the wire. */
export type JournalEntryDto = JournalEntryDto_Serialize | JournalEntryDto_Deserialize;

/**  Journal row on the wire. */
export type JournalEntryDto_Deserialize = {
	id: string,
	source: string,
	actor_kind: string,
	actor_name: string,
	command_or_title: string,
	working_directory: string,
	git_branch?: string | null,
	cli_provider?: string | null,
	scope?: string | null,
	project_id?: string | null,
	card_id?: string | null,
	terminal_id?: string | null,
	status: string,
	exit_code?: number | null,
	duration_ms?: number | null,
	cost_usd?: number | null,
	input_tokens?: number | null,
	output_tokens?: number | null,
	cache_read_tokens?: number | null,
	output_summary?: string | null,
	created_at_unix_ms: number,
};

/**  Journal row on the wire. */
export type JournalEntryDto_Serialize = {
	id: string,
	source: string,
	actor_kind: string,
	actor_name: string,
	command_or_title: string,
	working_directory: string,
	git_branch: string | null,
	cli_provider: string | null,
	scope: string | null,
	project_id: string | null,
	card_id: string | null,
	terminal_id: string | null,
	status: string,
	exit_code: number | null,
	duration_ms: number | null,
	cost_usd: number | null,
	input_tokens: number | null,
	output_tokens: number | null,
	cache_read_tokens: number | null,
	output_summary: string | null,
	created_at_unix_ms: number,
};

/**  Filters for listing journal rows over IPC. */
export type ListJournalEntriesRequest = ListJournalEntriesRequest_Serialize | ListJournalEntriesRequest_Deserialize;

/**  Filters for listing journal rows over IPC. */
export type ListJournalEntriesRequest_Deserialize = {
	/**  Substring search. */
	search?: string | null,
	/**  Project id filter. */
	project_ids?: string[],
	/**  Card id filter. */
	card_ids?: string[],
	/**  Actor kind token. */
	actor_kind?: string | null,
	/**  Source filters. */
	sources?: string[],
	/**  CLI provider filter. */
	cli_provider?: string | null,
	/**  Sort token. */
	sort?: string | null,
	/**  Page size. */
	limit?: number | null,
	/**  Page offset. */
	offset?: number | null,
};

/**  Filters for listing journal rows over IPC. */
export type ListJournalEntriesRequest_Serialize = {
	/**  Substring search. */
	search: string | null,
	/**  Project id filter. */
	project_ids: string[],
	/**  Card id filter. */
	card_ids: string[],
	/**  Actor kind token. */
	actor_kind: string | null,
	/**  Source filters. */
	sources: string[],
	/**  CLI provider filter. */
	cli_provider: string | null,
	/**  Sort token. */
	sort: string | null,
	/**  Page size. */
	limit: number | null,
	/**  Page offset. */
	offset: number | null,
};

/**  MCP probe response. */
export type McpProbeResultDto = McpProbeResultDto_Serialize | McpProbeResultDto_Deserialize;

/**  MCP probe response. */
export type McpProbeResultDto_Deserialize = {
	/**  Whether the probe succeeded. */
	ok: boolean,
	/**  Reported server name. */
	server_name?: string | null,
	/**  Reported server version. */
	server_version?: string | null,
	/**  Advertised tools. */
	tools: McpToolSummaryDto_Deserialize[],
	/**  Error message when `ok` is false. */
	error_message?: string | null,
};

/**  MCP probe response. */
export type McpProbeResultDto_Serialize = {
	/**  Whether the probe succeeded. */
	ok: boolean,
	/**  Reported server name. */
	server_name: string | null,
	/**  Reported server version. */
	server_version: string | null,
	/**  Advertised tools. */
	tools: McpToolSummaryDto_Serialize[],
	/**  Error message when `ok` is false. */
	error_message: string | null,
};

/**  Per-project MCP tool exposure flags. */
export type McpRagExposureDto = {
	/**  Expose `rag_search`. */
	expose_rag_search: boolean,
	/**  Expose `rag_status`. */
	expose_rag_status: boolean,
	/**  Expose `knowledge_list`. */
	expose_knowledge_list: boolean,
};

/**  MCP server configuration on the wire. */
export type McpServerDto = McpServerDto_Serialize | McpServerDto_Deserialize;

/**  MCP server configuration on the wire. */
export type McpServerDto_Deserialize = {
	/**  Server id slug. */
	id: string,
	/**  Display name. */
	display_name: string,
	/**  `global` or `project`. */
	scope_kind: string,
	/**  Project id when scoped. */
	project_id?: string | null,
	/**  Whether the entry is enabled. */
	enabled: boolean,
	/**  Transport definition. */
	transport: McpTransportDto_Deserialize,
};

/**  MCP server configuration on the wire. */
export type McpServerDto_Serialize = {
	/**  Server id slug. */
	id: string,
	/**  Display name. */
	display_name: string,
	/**  `global` or `project`. */
	scope_kind: string,
	/**  Project id when scoped. */
	project_id: string | null,
	/**  Whether the entry is enabled. */
	enabled: boolean,
	/**  Transport definition. */
	transport: McpTransportDto_Serialize,
};

/**  Body for adding or updating an MCP server. */
export type McpServerInputDto = McpServerInputDto_Serialize | McpServerInputDto_Deserialize;

/**  Body for adding or updating an MCP server. */
export type McpServerInputDto_Deserialize = {
	/**  Server id slug. */
	id: string,
	/**  Display name. */
	display_name: string,
	/**  Whether the entry is enabled. */
	enabled: boolean,
	/**  Transport definition. */
	transport: McpTransportDto_Deserialize,
};

/**  Body for adding or updating an MCP server. */
export type McpServerInputDto_Serialize = {
	/**  Server id slug. */
	id: string,
	/**  Display name. */
	display_name: string,
	/**  Whether the entry is enabled. */
	enabled: boolean,
	/**  Transport definition. */
	transport: McpTransportDto_Serialize,
};

/**  Tool metadata from `tools/list`. */
export type McpToolSummaryDto = McpToolSummaryDto_Serialize | McpToolSummaryDto_Deserialize;

/**  Tool metadata from `tools/list`. */
export type McpToolSummaryDto_Deserialize = {
	/**  Tool name. */
	name: string,
	/**  Optional description. */
	description?: string | null,
};

/**  Tool metadata from `tools/list`. */
export type McpToolSummaryDto_Serialize = {
	/**  Tool name. */
	name: string,
	/**  Optional description. */
	description: string | null,
};

/**  MCP connection settings on the wire. */
export type McpTransportDto = McpTransportDto_Serialize | McpTransportDto_Deserialize;

/**  MCP connection settings on the wire. */
export type McpTransportDto_Deserialize = {
	/**  `stdio` or `http`. */
	kind: string,
	/**  Stdio command. */
	command?: string | null,
	/**  Stdio arguments. */
	args: string[],
	/**  Stdio environment entries. */
	env: string[],
	/**  HTTP URL. */
	url?: string | null,
	/**  HTTP headers. */
	headers: string[],
};

/**  MCP connection settings on the wire. */
export type McpTransportDto_Serialize = {
	/**  `stdio` or `http`. */
	kind: string,
	/**  Stdio command. */
	command: string | null,
	/**  Stdio arguments. */
	args: string[],
	/**  Stdio environment entries. */
	env: string[],
	/**  HTTP URL. */
	url: string | null,
	/**  HTTP headers. */
	headers: string[],
};

/**  Durable project memory on the wire. */
export type MemoryDto = {
	/**  Stable memory id. */
	id: string,
	/**  Title. */
	title: string,
	/**  Body content. */
	content: string,
	/**  Tags for filtering. */
	tags: string[],
	/**  Provenance label. */
	source: string,
	/**  Kind label. */
	kind: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number | null,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number | null,
};

/**  Recommended next orchestration activity. */
export type NextCardActivityDto = 
/**  Scaffold `spec.md`. */
{ kind: "scaffold_spec" } | 
/**  Run agent skill. */
{ kind: "run_skill"; phase: string; skill_name: string; prompt_summary: string } | 
/**  Await human gate approval. */
{ kind: "await_human_gate"; gate: string } | 
/**  Run automated tests and collect evidence. */
{ kind: "test_run" } | 
/**  Run static analysis / architecture scan. */
{ kind: "code_scan" } | 
/**  Start an auto-fix agent iteration. */
{ kind: "trigger_auto_fix"; reason: string } | 
/**  Ready for code review. */
{ kind: "ready_for_review" } | 
/**  Record homolog deployment metadata. */
{ kind: "record_homolog_deployment" } | 
/**  Complete homolog validation checklist. */
{ kind: "complete_homolog_validation" } | 
/**  Promote card to production after homolog checks. */
{ kind: "promote_to_production" } | 
/**  Record production deployment metadata. */
{ kind: "record_production_deployment" } | 
/**  Generate release artifacts and close the card. */
{ kind: "complete_release" } | 
/**  Card flow complete. */
{ kind: "complete" } | 
/**  Wait for agent capacity or external action. */
{ kind: "wait_for_agent_slot" };

/**  Short-lived code shown on the host for remote pairing. */
export type PairingChallengeDto = {
	/**  Numeric or alphanumeric pairing code. */
	code: string,
	/**  Expiry instant (Unix ms). */
	expires_at_unix_ms: number,
};

/**  Per-project agent defaults on the wire. */
export type ProjectAgentDefaultsDto = ProjectAgentDefaultsDto_Serialize | ProjectAgentDefaultsDto_Deserialize;

/**  Per-project agent defaults on the wire. */
export type ProjectAgentDefaultsDto_Deserialize = {
	/**  Optional project default agent slug. */
	project_agent_kind?: string | null,
	/**  Stage override slugs. */
	stage_agent_kinds: { [key in string]: string },
};

/**  Per-project agent defaults on the wire. */
export type ProjectAgentDefaultsDto_Serialize = {
	/**  Optional project default agent slug. */
	project_agent_kind: string | null,
	/**  Stage override slugs. */
	stage_agent_kinds: { [key in string]: string },
};

/**  Project analysis on the wire. */
export type ProjectAnalysisDto = ProjectAnalysisDto_Serialize | ProjectAnalysisDto_Deserialize;

/**  Project analysis on the wire. */
export type ProjectAnalysisDto_Deserialize = {
	/**  Workspace root path. */
	root_path: string,
	/**  Directory exists. */
	directory_exists: boolean,
	/**  Git repository present. */
	is_git_repo: boolean,
	/**  Current branch when applicable. */
	git_branch?: string | null,
	/**  `.orch-v3` directory present. */
	has_orch_v3: boolean,
	/**  `AGENTS.md` present. */
	has_agents_md: boolean,
	/**  Detected technology stacks. */
	detected_stacks: DetectedStackDto[],
	/**  Installed agent count on host. */
	detected_agents_count: number,
};

/**  Project analysis on the wire. */
export type ProjectAnalysisDto_Serialize = {
	/**  Workspace root path. */
	root_path: string,
	/**  Directory exists. */
	directory_exists: boolean,
	/**  Git repository present. */
	is_git_repo: boolean,
	/**  Current branch when applicable. */
	git_branch: string | null,
	/**  `.orch-v3` directory present. */
	has_orch_v3: boolean,
	/**  `AGENTS.md` present. */
	has_agents_md: boolean,
	/**  Detected technology stacks. */
	detected_stacks: DetectedStackDto[],
	/**  Installed agent count on host. */
	detected_agents_count: number,
};

/**  Project summary on the wire. */
export type ProjectDto = ProjectDto_Serialize | ProjectDto_Deserialize;

/**  Project summary on the wire. */
export type ProjectDto_Deserialize = {
	/**  Stable id slug. */
	id: string,
	/**  Display label. */
	display_name: string,
	/**  Workspace root path. */
	path: string,
	/**  Favorite flag. */
	favorite: boolean,
	/**  Last activation timestamp (RFC3339 UTC). */
	last_opened_at?: string | null,
	/**  Stack tags for catalog filters. */
	stack_tags: string[],
	/**  Catalog kind (`repository` or `standalone_rag`). */
	kind: string,
	/**  Lightweight readiness (`ready` or `needs_setup`). */
	health_status: string,
};

/**  Project summary on the wire. */
export type ProjectDto_Serialize = {
	/**  Stable id slug. */
	id: string,
	/**  Display label. */
	display_name: string,
	/**  Workspace root path. */
	path: string,
	/**  Favorite flag. */
	favorite: boolean,
	/**  Last activation timestamp (RFC3339 UTC). */
	last_opened_at?: string,
	/**  Stack tags for catalog filters. */
	stack_tags: string[],
	/**  Catalog kind (`repository` or `standalone_rag`). */
	kind: string,
	/**  Lightweight readiness (`ready` or `needs_setup`). */
	health_status: string,
};

/**  File or directory entry relative to the project root. */
export type ProjectFileEntryDto = {
	/**  Base name (not a full path). */
	name: string,
	/**  Path relative to project root. */
	relative_path: string,
	/**  True when the entry is a directory. */
	is_directory: boolean,
};

/**  Read-only preview of a text file in the worktree. */
export type ProjectFilePreviewDto = {
	/**  Path relative to project root. */
	relative_path: string,
	/**  On-disk byte size. */
	size_bytes: number,
	/**  True when the file is treated as binary. */
	is_binary: boolean,
	/**  True when UTF-8 content was truncated for transport. */
	truncated: boolean,
	/**  UTF-8 text preview (may be empty for binary files). */
	content: string,
};

/**  Project init outcome on the wire. */
export type ProjectInitResultDto = ProjectInitResultDto_Serialize | ProjectInitResultDto_Deserialize;

/**  Project init outcome on the wire. */
export type ProjectInitResultDto_Deserialize = {
	/**  Registered project. */
	project: ProjectDto_Deserialize,
	/**  Created file paths. */
	created_files: string[],
	/**  Skipped paths. */
	skipped_files: string[],
	/**  Whether git was initialized. */
	git_initialized: boolean,
};

/**  Project init outcome on the wire. */
export type ProjectInitResultDto_Serialize = {
	/**  Registered project. */
	project: ProjectDto_Serialize,
	/**  Created file paths. */
	created_files: string[],
	/**  Skipped paths. */
	skipped_files: string[],
	/**  Whether git was initialized. */
	git_initialized: boolean,
};

/**  Project economics summary on the wire. */
export type ProjectQualitySummaryDto = {
	/**  Total runs. */
	total_runs: number | null,
	/**  Total tokens. */
	total_tokens: number | null,
	/**  Total USD cost. */
	total_cost_usd: number | null,
	/**  Gate pass rate between 0 and 1. */
	gate_pass_rate: number | null,
	/**  Per-agent breakdown. */
	by_agent_kind: AgentKindBreakdownDto[],
};

/**  Promotion response with updated card. */
export type PromoteCardToProductionDto = PromoteCardToProductionDto_Serialize | PromoteCardToProductionDto_Deserialize;

/**  Promotion response with updated card. */
export type PromoteCardToProductionDto_Deserialize = {
	/**  Updated board card. */
	card: CardDto_Deserialize,
	/**  Saved rollout record. */
	rollout: CardRolloutRecordDto_Deserialize,
};

/**  Promotion response with updated card. */
export type PromoteCardToProductionDto_Serialize = {
	/**  Updated board card. */
	card: CardDto_Serialize,
	/**  Saved rollout record. */
	rollout: CardRolloutRecordDto_Serialize,
};

/**  Stored web push endpoint. */
export type PushSubscriptionDto = PushSubscriptionDto_Serialize | PushSubscriptionDto_Deserialize;

/**  Stored web push endpoint. */
export type PushSubscriptionDto_Deserialize = {
	/**  Subscription id. */
	id: string,
	/**  Optional paired device id. */
	device_id?: string | null,
	/**  Push service URL. */
	endpoint: string,
	/**  Client public key (base64). */
	p256dh: string,
	/**  Auth secret (base64). */
	auth_secret: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
};

/**  Stored web push endpoint. */
export type PushSubscriptionDto_Serialize = {
	/**  Subscription id. */
	id: string,
	/**  Optional paired device id. */
	device_id: string | null,
	/**  Push service URL. */
	endpoint: string,
	/**  Client public key (base64). */
	p256dh: string,
	/**  Auth secret (base64). */
	auth_secret: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number,
};

/**  RAG settings on the wire. */
export type RagConfigDto = {
	/**  Whether RAG is enabled. */
	enabled: boolean,
	/**  Chunk size in characters. */
	chunk_size: number,
	/**  Chunk overlap in characters. */
	chunk_overlap: number,
	/**  Include globs. */
	include_globs: string[],
	/**  Exclude globs. */
	exclude_globs: string[],
};

/**  Observed RAG index metadata. */
export type RagIndexStatusDto = RagIndexStatusDto_Serialize | RagIndexStatusDto_Deserialize;

/**  Observed RAG index metadata. */
export type RagIndexStatusDto_Deserialize = {
	/**  Config enabled flag mirrored for convenience. */
	enabled: boolean,
	/**  Whether a non-empty index exists. */
	indexed: boolean,
	/**  Indexed document count. */
	document_count: number,
	/**  Indexed chunk count. */
	chunk_count: number,
	/**  Last successful index time (Unix ms). */
	last_indexed_at_unix_ms?: number | null,
	/**  Last error message. */
	last_error?: string | null,
};

/**  Observed RAG index metadata. */
export type RagIndexStatusDto_Serialize = {
	/**  Config enabled flag mirrored for convenience. */
	enabled: boolean,
	/**  Whether a non-empty index exists. */
	indexed: boolean,
	/**  Indexed document count. */
	document_count: number,
	/**  Indexed chunk count. */
	chunk_count: number,
	/**  Last successful index time (Unix ms). */
	last_indexed_at_unix_ms: number | null,
	/**  Last error message. */
	last_error: string | null,
};

/**  Ranked search result row. */
export type RagSearchHitDto = {
	/**  Source path relative to the project root. */
	source_path: string,
	/**  Source kind token. */
	source_kind: string,
	/**  Snippet text. */
	snippet: string,
	/**  Relevance score. */
	score: number | null,
	/**  Chunk index within the source. */
	chunk_index: number,
};

/**  Configuration plus index snapshot. */
export type RagStatusDto = RagStatusDto_Serialize | RagStatusDto_Deserialize;

/**  Configuration plus index snapshot. */
export type RagStatusDto_Deserialize = {
	/**  Persisted settings. */
	config: RagConfigDto,
	/**  Observed index status. */
	status: RagIndexStatusDto_Deserialize,
};

/**  Configuration plus index snapshot. */
export type RagStatusDto_Serialize = {
	/**  Persisted settings. */
	config: RagConfigDto,
	/**  Observed index status. */
	status: RagIndexStatusDto_Serialize,
};

/**  SQLite workspace index statistics. */
export type ReadModelStatusDto = ReadModelStatusDto_Serialize | ReadModelStatusDto_Deserialize;

/**  SQLite workspace index statistics. */
export type ReadModelStatusDto_Deserialize = {
	/**  Schema version of the index file. */
	schema_version: number,
	/**  Last full rebuild instant (Unix ms). */
	last_rebuilt_unix_ms?: number | null,
	/**  Indexed project count. */
	project_count: number,
	/**  Indexed card count. */
	card_count: number,
	/**  Indexed sprint count. */
	sprint_count: number,
	/**  Indexed knowledge row count. */
	knowledge_count: number,
	/**  Indexed skill count. */
	skill_count: number,
};

/**  SQLite workspace index statistics. */
export type ReadModelStatusDto_Serialize = {
	/**  Schema version of the index file. */
	schema_version: number,
	/**  Last full rebuild instant (Unix ms). */
	last_rebuilt_unix_ms: number | null,
	/**  Indexed project count. */
	project_count: number,
	/**  Indexed card count. */
	card_count: number,
	/**  Indexed sprint count. */
	sprint_count: number,
	/**  Indexed knowledge row count. */
	knowledge_count: number,
	/**  Indexed skill count. */
	skill_count: number,
};

/**  Request body for recording a deployment. */
export type RecordCardDeploymentBody = RecordCardDeploymentBody_Serialize | RecordCardDeploymentBody_Deserialize;

/**  Request body for recording a deployment. */
export type RecordCardDeploymentBody_Deserialize = {
	/**  `homolog` or `production`. */
	environment: string,
	/**  Version label. */
	version: string,
	/**  Feature flag key. */
	feature_flag: string,
	/**  Rollout percentage. */
	rollout_percentage: number,
	/**  Optional pipeline URL. */
	pipeline_url?: string | null,
	/**  Deployment status token. */
	status: string,
	/**  Operator notes. */
	notes: string,
};

/**  Request body for recording a deployment. */
export type RecordCardDeploymentBody_Serialize = {
	/**  `homolog` or `production`. */
	environment: string,
	/**  Version label. */
	version: string,
	/**  Feature flag key. */
	feature_flag: string,
	/**  Rollout percentage. */
	rollout_percentage: number,
	/**  Optional pipeline URL. */
	pipeline_url: string | null,
	/**  Deployment status token. */
	status: string,
	/**  Operator notes. */
	notes: string,
};

/**  Body for registering a web push subscription. */
export type RegisterPushSubscriptionBody = RegisterPushSubscriptionBody_Serialize | RegisterPushSubscriptionBody_Deserialize;

/**  Body for registering a web push subscription. */
export type RegisterPushSubscriptionBody_Deserialize = {
	/**  Push service URL. */
	endpoint: string,
	/**  Client public key (base64). */
	p256dh: string,
	/**  Auth secret (base64). */
	auth_secret: string,
	/**  Optional paired device id. */
	device_id?: string | null,
};

/**  Body for registering a web push subscription. */
export type RegisterPushSubscriptionBody_Serialize = {
	/**  Push service URL. */
	endpoint: string,
	/**  Client public key (base64). */
	p256dh: string,
	/**  Auth secret (base64). */
	auth_secret: string,
	/**  Optional paired device id. */
	device_id: string | null,
};

/**  JSON-serializable DTO. */
export type RequestApprovalBody = {
	/**  `card_id` field. */
	card_id: string,
	/**  `scope_token` field. */
	scope_token: string,
	/**  `scope_label` field. */
	scope_label: string,
	/**  `required` field. */
	required: boolean,
	/**  `requested_by` field. */
	requested_by: string,
};

export type ReviewFindingDto = ReviewFindingDto_Serialize | ReviewFindingDto_Deserialize;

export type ReviewFindingDto_Deserialize = {
	id: string,
	severity: string,
	message: string,
	file_path?: string | null,
	line?: number | null,
	resolved: boolean,
};

export type ReviewFindingDto_Serialize = {
	id: string,
	severity: string,
	message: string,
	file_path: string | null,
	line: number | null,
	resolved: boolean,
};

/**  Deployment summary for one environment. */
export type RolloutDeploymentDto = RolloutDeploymentDto_Serialize | RolloutDeploymentDto_Deserialize;

/**  Deployment summary for one environment. */
export type RolloutDeploymentDto_Deserialize = {
	/**  `homolog` or `production`. */
	environment: string,
	/**  Version label. */
	version: string,
	/**  Feature flag key. */
	feature_flag: string,
	/**  Rollout percentage (`0`–`100`). */
	rollout_percentage: number,
	/**  Optional pipeline URL. */
	pipeline_url?: string | null,
	/**  Deployment status token. */
	status: string,
	/**  Deploy timestamp (RFC3339) when set. */
	deployed_at?: string | null,
	/**  Operator notes. */
	notes: string,
};

/**  Deployment summary for one environment. */
export type RolloutDeploymentDto_Serialize = {
	/**  `homolog` or `production`. */
	environment: string,
	/**  Version label. */
	version: string,
	/**  Feature flag key. */
	feature_flag: string,
	/**  Rollout percentage (`0`–`100`). */
	rollout_percentage: number,
	/**  Optional pipeline URL. */
	pipeline_url: string | null,
	/**  Deployment status token. */
	status: string,
	/**  Deploy timestamp (RFC3339) when set. */
	deployed_at: string | null,
	/**  Operator notes. */
	notes: string,
};

/**  Homolog validation checklist row. */
export type RolloutValidationItemDto = {
	/**  Stable row id. */
	id: string,
	/**  `criterion` or `regression`. */
	kind: string,
	/**  Display code (e.g. `CRITERION-1`). */
	code: string,
	/**  Human-readable label. */
	label: string,
	/**  `pending`, `passed`, or `failed`. */
	status: string,
	/**  Evidence note. */
	evidence_note: string,
};

/**  Project rule on the wire. */
export type RuleDto = {
	/**  Stable rule id. */
	id: string,
	/**  Rule name. */
	name: string,
	/**  Human description. */
	description: string,
	/**  Severity token. */
	severity: string,
	/**  Scope token. */
	scope: string,
	/**  Match pattern. */
	pattern: string,
	/**  Created at (Unix ms). */
	created_at_unix_ms: number | null,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number | null,
};

/**  Full project sync report. */
export type RuleSyncReportDto = {
	/**  Project id. */
	project_id: string,
	/**  Per-provider outcomes. */
	entries: AgentRuleSyncEntryDto[],
};

/**  Session economics row on the wire. */
export type SessionMetricDto = SessionMetricDto_Serialize | SessionMetricDto_Deserialize;

/**  Session economics row on the wire. */
export type SessionMetricDto_Deserialize = {
	/**  Metric id. */
	id: string,
	/**  Optional card id. */
	card_id?: string | null,
	/**  Agent kind slug. */
	agent_kind_slug: string,
	/**  Input tokens. */
	input_tokens: number | null,
	/**  Output tokens. */
	output_tokens: number | null,
	/**  Cache read tokens. */
	cache_read_tokens: number | null,
	/**  USD cost. */
	cost_usd: number | null,
	/**  Gate verdict token. */
	gate_verdict: string,
	/**  Duration ms. */
	duration_ms: number | null,
	/**  Recorded at unix ms. */
	recorded_at_unix_ms: number | null,
};

/**  Session economics row on the wire. */
export type SessionMetricDto_Serialize = {
	/**  Metric id. */
	id: string,
	/**  Optional card id. */
	card_id: string | null,
	/**  Agent kind slug. */
	agent_kind_slug: string,
	/**  Input tokens. */
	input_tokens: number | null,
	/**  Output tokens. */
	output_tokens: number | null,
	/**  Cache read tokens. */
	cache_read_tokens: number | null,
	/**  USD cost. */
	cost_usd: number | null,
	/**  Gate verdict token. */
	gate_verdict: string,
	/**  Duration ms. */
	duration_ms: number | null,
	/**  Recorded at unix ms. */
	recorded_at_unix_ms: number | null,
};

/**  Project skill on the wire. */
export type SkillDto = {
	/**  Skill slug. */
	slug: string,
	/**  Display name. */
	name: string,
	/**  Short description. */
	description: string,
	/**  Markdown body. */
	body_markdown: string,
	/**  Tags. */
	tags: string[],
	/**  Updated at unix ms. */
	updated_at_unix_ms: number | null,
};

/**  Sprint aggregate on the wire. */
export type SprintDto = SprintDto_Serialize | SprintDto_Deserialize;

/**  Sprint aggregate on the wire. */
export type SprintDto_Deserialize = {
	/**  Stable sprint id. */
	id: string,
	/**  `"global"` or `"project"`. */
	scope_kind: string,
	/**  Owning project when scope is project. */
	project_id?: string | null,
	/**  Display name. */
	name: string,
	/**  Sprint objective text. */
	goal: string,
	/**  Start instant (Unix ms). */
	start_date_unix_ms: number | null,
	/**  Optional end instant (Unix ms). */
	end_date_unix_ms?: number | null,
	/**  Status token. */
	status: string,
	/**  Linked board cards as `project_id:card_id` tokens. */
	linked_card_links: string[],
	/**  Additional linked project ids. */
	linked_project_ids: string[],
	/**  Created at (Unix ms). */
	created_at_unix_ms: number | null,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number | null,
};

/**  Sprint aggregate on the wire. */
export type SprintDto_Serialize = {
	/**  Stable sprint id. */
	id: string,
	/**  `"global"` or `"project"`. */
	scope_kind: string,
	/**  Owning project when scope is project. */
	project_id: string | null,
	/**  Display name. */
	name: string,
	/**  Sprint objective text. */
	goal: string,
	/**  Start instant (Unix ms). */
	start_date_unix_ms: number | null,
	/**  Optional end instant (Unix ms). */
	end_date_unix_ms: number | null,
	/**  Status token. */
	status: string,
	/**  Linked board cards as `project_id:card_id` tokens. */
	linked_card_links: string[],
	/**  Additional linked project ids. */
	linked_project_ids: string[],
	/**  Created at (Unix ms). */
	created_at_unix_ms: number | null,
	/**  Last updated at (Unix ms). */
	updated_at_unix_ms: number | null,
};

/**  Linked card status histogram for a sprint. */
export type SprintReportDto = {
	/**  Sprint the report describes. */
	sprint_id: string,
	/**  Total linked cards counted. */
	total_linked_cards: number,
	/**  Counts keyed by card status token (includes `"missing"`). */
	cards_by_status: { [key in string]: number },
	/**  Cards in the done column. */
	done_count: number,
	/**  Ratio of done to total linked (0.0–1.0). */
	completion_ratio: number | null,
};

/**  Arguments for spawning a terminal session over IPC. */
export type StartTerminalSessionRequest = StartTerminalSessionRequest_Serialize | StartTerminalSessionRequest_Deserialize;

/**  Arguments for spawning a terminal session over IPC. */
export type StartTerminalSessionRequest_Deserialize = {
	/**  Optional project anchor. */
	project_id?: string | null,
	/**  Relative or absolute working directory hint. */
	working_directory?: string | null,
	/**  Legacy agent slug alias. */
	agent_slug?: string | null,
	/**  CLI provider id or `shell`. */
	cli_provider?: string | null,
	/**  Tab title override. */
	title?: string | null,
	/**  Scope token. */
	scope?: string | null,
	/**  Linked card id. */
	card_id?: string | null,
};

/**  Arguments for spawning a terminal session over IPC. */
export type StartTerminalSessionRequest_Serialize = {
	/**  Optional project anchor. */
	project_id: string | null,
	/**  Relative or absolute working directory hint. */
	working_directory: string | null,
	/**  Legacy agent slug alias. */
	agent_slug: string | null,
	/**  CLI provider id or `shell`. */
	cli_provider: string | null,
	/**  Tab title override. */
	title: string | null,
	/**  Scope token. */
	scope: string | null,
	/**  Linked card id. */
	card_id: string | null,
};

/**  Write outcome for one steering path. */
export type SyncedRuleActionDto = 
/**  Content was written. */
"written" | 
/**  Content already matched. */
"unchanged";

/**  One synced steering path. */
export type SyncedRuleFileDto = {
	/**  Project-relative path. */
	relative_path: string,
	/**  Whether the file changed. */
	action: SyncedRuleActionDto,
};

/**  Wire format for health snapshots. */
export type SystemHealthDto = {
	/**  Workspace version. */
	version: string,
	/**  Status token. */
	status: HealthStatusDto,
	/**  RFC3339 timestamp. */
	checked_at: string,
};

/**  Payload for terminal output events (Tauri `emit` / frontend listeners). */
export type TerminalOutputEventDto = {
	/**  Active PTY session id. */
	session_id: string,
	/**  UTF-8 terminal output chunk. */
	data: string,
};

/**  Interactive PTY session on the wire. */
export type TerminalSessionDto = TerminalSessionDto_Serialize | TerminalSessionDto_Deserialize;

/**  Interactive PTY session on the wire. */
export type TerminalSessionDto_Deserialize = {
	/**  Session id. */
	id: string,
	/**  Tab title. */
	title: string,
	/**  Active CLI provider (`shell` or agent slug). */
	cli_provider: string,
	/**  Scope token. */
	scope: string,
	/**  Linked project id. */
	project_id?: string | null,
	/**  Linked card id. */
	card_id?: string | null,
	/**  Resolved working directory. */
	working_directory: string,
	/**  Lifecycle state token. */
	state: string,
	/**  Exit code when state is exited. */
	exit_code?: number | null,
	/**  Creation unix millis. */
	created_at_unix_ms: number,
	/**  Legacy alias for cli_provider when not shell. */
	agent_slug?: string | null,
};

/**  Interactive PTY session on the wire. */
export type TerminalSessionDto_Serialize = {
	/**  Session id. */
	id: string,
	/**  Tab title. */
	title: string,
	/**  Active CLI provider (`shell` or agent slug). */
	cli_provider: string,
	/**  Scope token. */
	scope: string,
	/**  Linked project id. */
	project_id: string | null,
	/**  Linked card id. */
	card_id: string | null,
	/**  Resolved working directory. */
	working_directory: string,
	/**  Lifecycle state token. */
	state: string,
	/**  Exit code when state is exited. */
	exit_code: number | null,
	/**  Creation unix millis. */
	created_at_unix_ms: number,
	/**  Legacy alias for cli_provider when not shell. */
	agent_slug: string | null,
};

export type TestLevelResultDto = {
	level: string,
	passed: number,
	failed: number,
	skipped: number,
	output_excerpt: string,
};

export type TraceabilityRowDto = TraceabilityRowDto_Serialize | TraceabilityRowDto_Deserialize;

export type TraceabilityRowDto_Deserialize = {
	criterion_id: string,
	test_case_id?: string | null,
	task_id?: string | null,
	finding_id?: string | null,
};

export type TraceabilityRowDto_Serialize = {
	criterion_id: string,
	test_case_id: string | null,
	task_id: string | null,
	finding_id: string | null,
};

/**  Fields accepted when updating an existing ADR. */
export type UpdateAdrInputDto = UpdateAdrInputDto_Serialize | UpdateAdrInputDto_Deserialize;

/**  Fields accepted when updating an existing ADR. */
export type UpdateAdrInputDto_Deserialize = {
	/**  ADR title. */
	title: string,
	/**  Context section body. */
	context: string,
	/**  Decision section body. */
	decision: string,
	/**  Consequences section body. */
	consequences: string,
	/**  Optional status token. */
	status?: string | null,
};

/**  Fields accepted when updating an existing ADR. */
export type UpdateAdrInputDto_Serialize = {
	/**  ADR title. */
	title: string,
	/**  Context section body. */
	context: string,
	/**  Decision section body. */
	decision: string,
	/**  Consequences section body. */
	consequences: string,
	/**  Optional status token. */
	status: string | null,
};

/**  Request body for updating validation rows. */
export type UpdateCardRolloutValidationBody = UpdateCardRolloutValidationBody_Serialize | UpdateCardRolloutValidationBody_Deserialize;

/**  Request body for updating validation rows. */
export type UpdateCardRolloutValidationBody_Deserialize = {
	/**  Existing row id (omit when adding). */
	validation_id?: string | null,
	/**  Kind when adding a row. */
	kind?: string | null,
	/**  Code when adding a row. */
	code?: string | null,
	/**  Label when adding a row. */
	label?: string | null,
	/**  New status token. */
	status: string,
	/**  Evidence note. */
	evidence_note: string,
};

/**  Request body for updating validation rows. */
export type UpdateCardRolloutValidationBody_Serialize = {
	/**  Existing row id (omit when adding). */
	validation_id: string | null,
	/**  Kind when adding a row. */
	kind: string | null,
	/**  Code when adding a row. */
	code: string | null,
	/**  Label when adding a row. */
	label: string | null,
	/**  New status token. */
	status: string,
	/**  Evidence note. */
	evidence_note: string,
};

/**  Fields accepted when updating an existing project memory. */
export type UpdateMemoryInputDto = {
	/**  Memory title. */
	title: string,
	/**  Markdown or plain body. */
	content: string,
	/**  Classification tags. */
	tags: string[],
	/**  Provenance label. */
	source: string,
	/**  Kind token (for example `note`). */
	kind: string,
};

/**  Request body for updating RAG settings. */
export type UpdateRagConfigInputDto = {
	/**  Whether RAG is enabled. */
	enabled: boolean,
	/**  Chunk size in characters. */
	chunk_size: number,
	/**  Chunk overlap in characters. */
	chunk_overlap: number,
	/**  Include globs. */
	include_globs: string[],
	/**  Exclude globs. */
	exclude_globs: string[],
};

/**  Fields accepted when updating an existing project rule. */
export type UpdateRuleInputDto = {
	/**  Rule name. */
	name: string,
	/**  Human-readable description. */
	description: string,
	/**  Severity token. */
	severity: string,
	/**  Scope token. */
	scope: string,
	/**  Match pattern. */
	pattern: string,
};

/**  Fields accepted when updating an existing sprint. */
export type UpdateSprintInputDto = UpdateSprintInputDto_Serialize | UpdateSprintInputDto_Deserialize;

/**  Fields accepted when updating an existing sprint. */
export type UpdateSprintInputDto_Deserialize = {
	/**  Display name. */
	name: string,
	/**  Sprint goal summary. */
	goal: string,
	/**  Inclusive start instant (Unix ms). */
	start_date_unix_ms: number | null,
	/**  Optional inclusive end instant (Unix ms). */
	end_date_unix_ms?: number | null,
	/**  Optional lifecycle status token. */
	status?: string | null,
};

/**  Fields accepted when updating an existing sprint. */
export type UpdateSprintInputDto_Serialize = {
	/**  Display name. */
	name: string,
	/**  Sprint goal summary. */
	goal: string,
	/**  Inclusive start instant (Unix ms). */
	start_date_unix_ms: number | null,
	/**  Optional inclusive end instant (Unix ms). */
	end_date_unix_ms: number | null,
	/**  Optional lifecycle status token. */
	status: string | null,
};

/**  One row from workspace FTS search. */
export type WorkspaceSearchHitDto = {
	/**  Owning project id. */
	project_id: string,
	/**  Entity id within the project. */
	entity_id: string,
	/**  Hit kind token (`card`, `sprint`, `knowledge`, `skill`). */
	kind: string,
	/**  Display title. */
	title: string,
	/**  Snippet or summary text. */
	snippet: string,
	/**  Last updated instant (Unix ms). */
	updated_at_unix_ms: number,
};

/**  Interactive permission approval row (PR-02). */
export type InteractiveApprovalDto = {
	id: string,
	project_id?: string | null,
	agent_profile_slug: string,
	stage: string,
	action_kind: string,
	target: string,
	command_or_detail?: string | null,
	risk_rationale: string,
	permission_ceiling_mode: string,
	status: string,
	session_grant_active: boolean,
	decided_by?: string | null,
	decision_rationale?: string | null,
	created_at_unix_ms: number,
	updated_at_unix_ms: number,
};

/**  Permission evaluation request body. */
export type EvaluateInteractivePermissionBodyDto = {
	project_id?: string | null,
	agent_profile_slug: string,
	stage: string,
	action_kind: string,
	target: string,
	command_or_detail?: string | null,
	risk_rationale: string,
};

/**  Permission evaluation response. */
export type EvaluateInteractivePermissionResultDto = {
	allowed: boolean,
	approval?: InteractiveApprovalDto | null,
};

/**  Decide interactive approval body. */
export type DecideInteractiveApprovalBodyDto = {
	decision: string,
	decided_by: string,
	rationale?: string | null,
};

/**  Vault secret metadata (no value). */
export type VaultSecretMetadataDto = {
	scope_token: string,
	project_id?: string | null,
	key: string,
	label: string,
	description?: string | null,
	allowed_agent_profile_slugs: string[],
	reference: string,
	created_at_unix_ms: number,
	updated_at_unix_ms: number,
};

/**  Upsert vault secret body. */
export type UpsertVaultSecretBodyDto = {
	scope: string,
	project_id?: string | null,
	key: string,
	label: string,
	description?: string | null,
	allowed_agent_profile_slugs: string[],
	value: string,
};

/**  Upsert vault secret response. */
export type VaultSecretUpsertResultDto = {
	metadata: VaultSecretMetadataDto,
	reference: string,
};

/**  Vault adapter status. */
export type VaultStatusDto = {
	backend: string,
};
