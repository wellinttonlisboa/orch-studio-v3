import { createElement, type ReactNode, useMemo } from "react";
import { type Gateways, GatewaysContext } from "@/application/gateways";
import type { TransportKind } from "@/application/ports/systemGateway";
import { createAppQuit } from "@/infrastructure/desktop/appQuit";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";
import { createExternalLinks } from "@/infrastructure/desktop/externalLinks";
import { createPersonNotices } from "@/infrastructure/desktop/personNotices";
import { createWindowFrame } from "@/infrastructure/desktop/windowFrame";
import { createAttachedFiles } from "@/infrastructure/files/attachedFiles";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpAgentProfileGateway } from "@/infrastructure/transport/http/agentProfileGateway";
import { createHttpAgentRunGateway } from "@/infrastructure/transport/http/agentRunGateway";
import { createHttpAgentSessionGateway } from "@/infrastructure/transport/http/agentSessionGateway";
import { createHttpApprovalsGateway } from "@/infrastructure/transport/http/approvalsGateway";
import { createHttpAppUpdateGateway } from "@/infrastructure/transport/http/appUpdateGateway";
import { createHttpAttentionSettingsGateway } from "@/infrastructure/transport/http/attentionSettingsGateway";
import { createHttpAutomationsGateway } from "@/infrastructure/transport/http/automationsGateway";
import { createHttpBoardGateway } from "@/infrastructure/transport/http/boardGateway";
import { createHttpCardFollowUpGateway } from "@/infrastructure/transport/http/cardFollowUpGateway";
import { createHttpCardGitGateway } from "@/infrastructure/transport/http/cardGitGateway";
import { createHttpCardOrchestrationGateway } from "@/infrastructure/transport/http/cardOrchestrationGateway";
import { createHttpCardReviewNoteGateway } from "@/infrastructure/transport/http/cardReviewNoteGateway";
import { resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { createHttpCopyMergeGateway } from "@/infrastructure/transport/http/copyMergeGateway";
import { createHttpDevicesGateway } from "@/infrastructure/transport/http/devicesGateway";
import { createHttpDoctorGateway } from "@/infrastructure/transport/http/doctorGateway";
import { createHttpFlowGateway } from "@/infrastructure/transport/http/flowGateway";
import { createHttpGitGateway } from "@/infrastructure/transport/http/gitGateway";
import { createHttpInitiativeGateway } from "@/infrastructure/transport/http/initiativeGateway";
import { createHttpIssueGateway } from "@/infrastructure/transport/http/issueGateway";
import { createHttpJournalGateway } from "@/infrastructure/transport/http/journalGateway";
import { createHttpKnowledgeGateway } from "@/infrastructure/transport/http/knowledgeGateway";
import { createHttpLabelGroupsGateway } from "@/infrastructure/transport/http/labelGroupsGateway";
import { createHttpMcpGateway } from "@/infrastructure/transport/http/mcpGateway";
import { createHttpMergeRequestGateway } from "@/infrastructure/transport/http/mergeRequestGateway";
import { createHttpMessageQueueGateway } from "@/infrastructure/transport/http/messageQueueGateway";
import { createHttpNotificationsGateway } from "@/infrastructure/transport/http/notificationsGateway";
import { createHttpOverviewGateway } from "@/infrastructure/transport/http/overviewGateway";
import { createHttpProjectActionGateway } from "@/infrastructure/transport/http/projectActionGateway";
import { createHttpProjectFilesGateway } from "@/infrastructure/transport/http/projectFilesGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpProjectWorkspaceGateway } from "@/infrastructure/transport/http/projectWorkspaceGateway";
import { createHttpQualityGateway } from "@/infrastructure/transport/http/qualityGateway";
import { createHttpReadModelGateway } from "@/infrastructure/transport/http/readModelGateway";
import { createHttpRegistryGateway } from "@/infrastructure/transport/http/registryGateway";
import { createHttpRequestQueueGateway } from "@/infrastructure/transport/http/requestQueueGateway";
import { createHttpSessionDurableGateway } from "@/infrastructure/transport/http/sessionDurableGateway";
import { createHttpSettingsGateway } from "@/infrastructure/transport/http/settingsGateway";
import { createHttpSkillsGateway } from "@/infrastructure/transport/http/skillsGateway";
import { createHttpSpecKitGateway } from "@/infrastructure/transport/http/specKitGateway";
import { createHttpSprintGateway } from "@/infrastructure/transport/http/sprintGateway";
import { createHttpStageHooksGateway } from "@/infrastructure/transport/http/stageHooksGateway";
import { createHttpSupportBundleGateway } from "@/infrastructure/transport/http/supportBundleGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createHttpTerminalGateway } from "@/infrastructure/transport/http/terminalGateway";
import { createHttpUsageGateway } from "@/infrastructure/transport/http/usageGateway";
import { createHttpVaultGateway } from "@/infrastructure/transport/http/vaultGateway";
import { createHttpVerificationGateway } from "@/infrastructure/transport/http/verificationGateway";
import { createHttpWorktreeGateway } from "@/infrastructure/transport/http/worktreeGateway";

/** True when running inside the Electron desktop shell (preload bridge present). */
export function isElectronRuntime(): boolean {
  return readDesktopApi() !== undefined;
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
    agentRun: createHttpAgentRunGateway(kind, baseUrl),
    agentSession: createHttpAgentSessionGateway(kind, baseUrl),
    copyMerge: createHttpCopyMergeGateway(baseUrl),
    messageQueue: createHttpMessageQueueGateway(kind, baseUrl),
    project: createHttpProjectGateway(kind, baseUrl),
    usage: createHttpUsageGateway(kind, baseUrl),
    overview: createHttpOverviewGateway(kind, baseUrl),
    requestQueue: createHttpRequestQueueGateway(kind, baseUrl),
    projectFiles: createHttpProjectFilesGateway(kind, baseUrl),
    board: createHttpBoardGateway(kind, baseUrl),
    labelGroups: createHttpLabelGroupsGateway(kind, baseUrl),
    cardOrchestration: createHttpCardOrchestrationGateway(kind, baseUrl),
    cardFollowUp: createHttpCardFollowUpGateway(kind, baseUrl),
    cardReviewNote: createHttpCardReviewNoteGateway(kind, baseUrl),
    git: createHttpGitGateway(kind, baseUrl),
    cardGit: createHttpCardGitGateway(kind, baseUrl),
    issue: createHttpIssueGateway(kind, baseUrl),
    mergeRequest: createHttpMergeRequestGateway(kind, baseUrl),
    journal: createHttpJournalGateway(kind, baseUrl),
    terminal: createHttpTerminalGateway(kind, baseUrl),
    projectAction: createHttpProjectActionGateway(kind, baseUrl),
    sprint: createHttpSprintGateway(kind, baseUrl),
    knowledge: createHttpKnowledgeGateway(kind, baseUrl),
    mcp: createHttpMcpGateway(kind, baseUrl),
    externalLinks: createExternalLinks(),
    attachedFiles: createAttachedFiles(),
    personNotices: createPersonNotices(),
    appQuit: createAppQuit(),
    windowFrame: createWindowFrame(),
    flow: createHttpFlowGateway(kind, baseUrl),
    settings: createHttpSettingsGateway(kind, baseUrl),
    skills: createHttpSkillsGateway(kind, baseUrl),
    registry: createHttpRegistryGateway(kind, baseUrl),
    projectWorkspace: createHttpProjectWorkspaceGateway(kind, baseUrl),
    initiative: createHttpInitiativeGateway(kind, baseUrl),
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
