import { createContext, createElement, type ReactNode, useContext, useMemo } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { AgentProfileGateway } from "@/application/ports/agentProfileGateway";
import type { AgentSessionGateway } from "@/application/ports/agentSessionGateway";
import type { ApprovalsGateway } from "@/application/ports/approvalsGateway";
import type { AppUpdateGateway } from "@/application/ports/appUpdateGateway";
import type { AttentionSettingsGateway } from "@/application/ports/attentionSettingsGateway";
import type { AutomationsGateway } from "@/application/ports/automationsGateway";
import type { BoardGateway } from "@/application/ports/boardGateway";
import type { CardOrchestrationGateway } from "@/application/ports/cardOrchestrationGateway";
import type { DevicesGateway } from "@/application/ports/devicesGateway";
import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { ExternalLinks } from "@/application/ports/externalLinks";
import type { FlowGateway } from "@/application/ports/flowGateway";
import type { GitGateway } from "@/application/ports/gitGateway";
import type { JournalGateway } from "@/application/ports/journalGateway";
import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { LabelGroupsGateway } from "@/application/ports/labelGroupsGateway";
import type { McpGateway } from "@/application/ports/mcpGateway";
import type { NotificationsGateway } from "@/application/ports/notificationsGateway";
import type { ProjectFilesGateway } from "@/application/ports/projectFilesGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { ProviderUsageGateway } from "@/application/ports/providerUsageGateway";
import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { RagGateway } from "@/application/ports/ragGateway";
import type { ReadModelGateway } from "@/application/ports/readModelGateway";
import type { SessionDurableGateway } from "@/application/ports/sessionDurableGateway";
import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { SpecKitGateway } from "@/application/ports/specKitGateway";
import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { StageHooksGateway } from "@/application/ports/stageHooksGateway";
import type { SupportBundleGateway } from "@/application/ports/supportBundleGateway";
import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import type { VaultGateway } from "@/application/ports/vaultGateway";
import type { VerificationGateway } from "@/application/ports/verificationGateway";
import type { WorktreeGateway } from "@/application/ports/worktreeGateway";
import { createExternalLinks } from "@/infrastructure/desktop/externalLinks";
import { readOrchDesktopApi } from "@/infrastructure/desktop/orchDesktopApi";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpAgentProfileGateway } from "@/infrastructure/transport/http/agentProfileGateway";
import { createHttpAgentSessionGateway } from "@/infrastructure/transport/http/agentSessionGateway";
import { createHttpApprovalsGateway } from "@/infrastructure/transport/http/approvalsGateway";
import { createHttpAppUpdateGateway } from "@/infrastructure/transport/http/appUpdateGateway";
import { createHttpAttentionSettingsGateway } from "@/infrastructure/transport/http/attentionSettingsGateway";
import { createHttpAutomationsGateway } from "@/infrastructure/transport/http/automationsGateway";
import { createHttpBoardGateway } from "@/infrastructure/transport/http/boardGateway";
import { createHttpCardOrchestrationGateway } from "@/infrastructure/transport/http/cardOrchestrationGateway";
import { resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { createHttpDevicesGateway } from "@/infrastructure/transport/http/devicesGateway";
import { createHttpDoctorGateway } from "@/infrastructure/transport/http/doctorGateway";
import { createHttpFlowGateway } from "@/infrastructure/transport/http/flowGateway";
import { createHttpGitGateway } from "@/infrastructure/transport/http/gitGateway";
import { createHttpJournalGateway } from "@/infrastructure/transport/http/journalGateway";
import { createHttpKnowledgeGateway } from "@/infrastructure/transport/http/knowledgeGateway";
import { createHttpLabelGroupsGateway } from "@/infrastructure/transport/http/labelGroupsGateway";
import { createHttpMcpGateway } from "@/infrastructure/transport/http/mcpGateway";
import { createHttpNotificationsGateway } from "@/infrastructure/transport/http/notificationsGateway";
import { createHttpProjectFilesGateway } from "@/infrastructure/transport/http/projectFilesGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpProviderUsageGateway } from "@/infrastructure/transport/http/providerUsageGateway";
import { createHttpQualityGateway } from "@/infrastructure/transport/http/qualityGateway";
import { createHttpRagGateway } from "@/infrastructure/transport/http/ragGateway";
import { createHttpReadModelGateway } from "@/infrastructure/transport/http/readModelGateway";
import { createHttpSessionDurableGateway } from "@/infrastructure/transport/http/sessionDurableGateway";
import { createHttpSettingsGateway } from "@/infrastructure/transport/http/settingsGateway";
import { createHttpSkillsGateway } from "@/infrastructure/transport/http/skillsGateway";
import { createHttpSpecKitGateway } from "@/infrastructure/transport/http/specKitGateway";
import { createHttpSprintGateway } from "@/infrastructure/transport/http/sprintGateway";
import { createHttpStageHooksGateway } from "@/infrastructure/transport/http/stageHooksGateway";
import { createHttpSupportBundleGateway } from "@/infrastructure/transport/http/supportBundleGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createHttpTerminalGateway } from "@/infrastructure/transport/http/terminalGateway";
import { createHttpVaultGateway } from "@/infrastructure/transport/http/vaultGateway";
import { createHttpVerificationGateway } from "@/infrastructure/transport/http/verificationGateway";
import { createHttpWorktreeGateway } from "@/infrastructure/transport/http/worktreeGateway";

export type Gateways = {
  appUpdate: AppUpdateGateway;
  system: SystemGateway;
  doctor: DoctorGateway;
  agent: AgentGateway;
  agentProfile: AgentProfileGateway;
  agentSession: AgentSessionGateway;
  project: ProjectGateway;
  providerUsage: ProviderUsageGateway;
  projectFiles: ProjectFilesGateway;
  board: BoardGateway;
  labelGroups: LabelGroupsGateway;
  cardOrchestration: CardOrchestrationGateway;
  git: GitGateway;
  journal: JournalGateway;
  terminal: TerminalGateway;
  sprint: SprintGateway;
  knowledge: KnowledgeGateway;
  rag: RagGateway;
  mcp: McpGateway;
  externalLinks: ExternalLinks;
  flow: FlowGateway;
  settings: SettingsGateway;
  skills: SkillsGateway;
  quality: QualityGateway;
  readModel: ReadModelGateway;
  devices: DevicesGateway;
  notifications: NotificationsGateway;
  approvals: ApprovalsGateway;
  automations: AutomationsGateway;
  attentionSettings: AttentionSettingsGateway;
  supportBundle: SupportBundleGateway;
  vault: VaultGateway;
  specKit: SpecKitGateway;
  sessionDurable: SessionDurableGateway;
  worktree: WorktreeGateway;
  verification: VerificationGateway;
  stageHooks: StageHooksGateway;
};

/** True when running inside the Electron desktop shell (preload bridge present). */
export function isElectronRuntime(): boolean {
  return readOrchDesktopApi() !== undefined;
}

/** Picks the transport label for the active runtime. */
export function selectTransport(): TransportKind {
  return isElectronRuntime() ? "electron" : "http";
}

export type GatewayOptions = {
  /** Desktop auto-update channel (Electron builder / future updater). */
  appUpdaterConfigured?: boolean;
};

/** Wires HTTP infrastructure adapters against the local sidecar or dev server. */
export function createGateways(
  kind: TransportKind = selectTransport(),
  _options: GatewayOptions = {},
): Gateways {
  const baseUrl = resolveApiBaseUrl();
  return {
    appUpdate: createHttpAppUpdateGateway(kind),
    system: createHttpSystemGateway(kind, baseUrl),
    doctor: createHttpDoctorGateway(kind, baseUrl),
    agent: createHttpAgentGateway(kind, baseUrl),
    agentProfile: createHttpAgentProfileGateway(kind, baseUrl),
    agentSession: createHttpAgentSessionGateway(kind, baseUrl),
    project: createHttpProjectGateway(kind, baseUrl),
    providerUsage: createHttpProviderUsageGateway(kind, baseUrl),
    projectFiles: createHttpProjectFilesGateway(kind, baseUrl),
    board: createHttpBoardGateway(kind, baseUrl),
    labelGroups: createHttpLabelGroupsGateway(kind, baseUrl),
    cardOrchestration: createHttpCardOrchestrationGateway(kind, baseUrl),
    git: createHttpGitGateway(kind, baseUrl),
    journal: createHttpJournalGateway(kind, baseUrl),
    terminal: createHttpTerminalGateway(kind, baseUrl),
    sprint: createHttpSprintGateway(kind, baseUrl),
    knowledge: createHttpKnowledgeGateway(kind, baseUrl),
    rag: createHttpRagGateway(kind, baseUrl),
    mcp: createHttpMcpGateway(kind, baseUrl),
    externalLinks: createExternalLinks(),
    flow: createHttpFlowGateway(kind, baseUrl),
    settings: createHttpSettingsGateway(kind, baseUrl),
    skills: createHttpSkillsGateway(kind, baseUrl),
    quality: createHttpQualityGateway(kind, baseUrl),
    readModel: createHttpReadModelGateway(kind, baseUrl),
    devices: createHttpDevicesGateway(kind, baseUrl),
    notifications: createHttpNotificationsGateway(kind, baseUrl),
    approvals: createHttpApprovalsGateway(kind, baseUrl),
    automations: createHttpAutomationsGateway(kind, baseUrl),
    attentionSettings: createHttpAttentionSettingsGateway(kind, baseUrl),
    supportBundle: createHttpSupportBundleGateway(kind, baseUrl),
    vault: createHttpVaultGateway(kind, baseUrl),
    specKit: createHttpSpecKitGateway(kind, baseUrl),
    sessionDurable: createHttpSessionDurableGateway(kind, baseUrl),
    worktree: createHttpWorktreeGateway(kind, baseUrl),
    verification: createHttpVerificationGateway(kind, baseUrl),
    stageHooks: createHttpStageHooksGateway(kind, baseUrl),
  };
}

const GatewaysContext = createContext<Gateways | null>(null);

export function GatewaysProvider({
  children,
  appUpdaterConfigured = false,
}: {
  children: ReactNode;
  appUpdaterConfigured?: boolean;
}) {
  const gateways = useMemo(
    () => createGateways(selectTransport(), { appUpdaterConfigured }),
    [appUpdaterConfigured],
  );
  return createElement(GatewaysContext.Provider, { value: gateways }, children);
}

export function useGateways(): Gateways {
  const ctx = useContext(GatewaysContext);
  if (!ctx) {
    throw new Error("useGateways must be used within GatewaysProvider");
  }
  return ctx;
}
