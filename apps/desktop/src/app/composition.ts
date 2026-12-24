import { createContext, createElement, type ReactNode, useContext, useMemo } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { AgentSessionGateway } from "@/application/ports/agentSessionGateway";
import type { AppUpdateGateway } from "@/application/ports/appUpdateGateway";
import type { BoardGateway } from "@/application/ports/boardGateway";
import type { CardOrchestrationGateway } from "@/application/ports/cardOrchestrationGateway";
import type { DevicesGateway } from "@/application/ports/devicesGateway";
import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { FlowGateway } from "@/application/ports/flowGateway";
import type { GitGateway } from "@/application/ports/gitGateway";
import type { JournalGateway } from "@/application/ports/journalGateway";
import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { McpGateway } from "@/application/ports/mcpGateway";
import type { NotificationsGateway } from "@/application/ports/notificationsGateway";
import type { ProjectFilesGateway } from "@/application/ports/projectFilesGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { RagGateway } from "@/application/ports/ragGateway";
import type { ReadModelGateway } from "@/application/ports/readModelGateway";
import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpAgentSessionGateway } from "@/infrastructure/transport/http/agentSessionGateway";
import { createHttpAppUpdateGateway } from "@/infrastructure/transport/http/appUpdateGateway";
import { createHttpBoardGateway } from "@/infrastructure/transport/http/boardGateway";
import { createHttpCardOrchestrationGateway } from "@/infrastructure/transport/http/cardOrchestrationGateway";
import { createHttpDevicesGateway } from "@/infrastructure/transport/http/devicesGateway";
import { createHttpDoctorGateway } from "@/infrastructure/transport/http/doctorGateway";
import { createHttpFlowGateway } from "@/infrastructure/transport/http/flowGateway";
import { createHttpGitGateway } from "@/infrastructure/transport/http/gitGateway";
import { createHttpJournalGateway } from "@/infrastructure/transport/http/journalGateway";
import { createHttpKnowledgeGateway } from "@/infrastructure/transport/http/knowledgeGateway";
import { createHttpMcpGateway } from "@/infrastructure/transport/http/mcpGateway";
import { createHttpNotificationsGateway } from "@/infrastructure/transport/http/notificationsGateway";
import { createHttpProjectFilesGateway } from "@/infrastructure/transport/http/projectFilesGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpQualityGateway } from "@/infrastructure/transport/http/qualityGateway";
import { createHttpRagGateway } from "@/infrastructure/transport/http/ragGateway";
import { createHttpReadModelGateway } from "@/infrastructure/transport/http/readModelGateway";
import { createHttpSettingsGateway } from "@/infrastructure/transport/http/settingsGateway";
import { createHttpSkillsGateway } from "@/infrastructure/transport/http/skillsGateway";
import { createHttpSprintGateway } from "@/infrastructure/transport/http/sprintGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createHttpTerminalGateway } from "@/infrastructure/transport/http/terminalGateway";
import { createTauriAgentGateway } from "@/infrastructure/transport/tauri/agentGateway";
import { createTauriAgentSessionGateway } from "@/infrastructure/transport/tauri/agentSessionGateway";
import { createTauriAppUpdateGateway } from "@/infrastructure/transport/tauri/appUpdateGateway";
import { createTauriBoardGateway } from "@/infrastructure/transport/tauri/boardGateway";
import { createTauriCardOrchestrationGateway } from "@/infrastructure/transport/tauri/cardOrchestrationGateway";
import { createTauriDevicesGateway } from "@/infrastructure/transport/tauri/devicesGateway";
import { createTauriDoctorGateway } from "@/infrastructure/transport/tauri/doctorGateway";
import { createTauriFlowGateway } from "@/infrastructure/transport/tauri/flowGateway";
import { createTauriGitGateway } from "@/infrastructure/transport/tauri/gitGateway";
import { createTauriJournalGateway } from "@/infrastructure/transport/tauri/journalGateway";
import { createTauriKnowledgeGateway } from "@/infrastructure/transport/tauri/knowledgeGateway";
import { createTauriMcpGateway } from "@/infrastructure/transport/tauri/mcpGateway";
import { createTauriNotificationsGateway } from "@/infrastructure/transport/tauri/notificationsGateway";
import { createTauriProjectFilesGateway } from "@/infrastructure/transport/tauri/projectFilesGateway";
import { createTauriProjectGateway } from "@/infrastructure/transport/tauri/projectGateway";
import { createTauriQualityGateway } from "@/infrastructure/transport/tauri/qualityGateway";
import { createTauriRagGateway } from "@/infrastructure/transport/tauri/ragGateway";
import { createTauriReadModelGateway } from "@/infrastructure/transport/tauri/readModelGateway";
import { createTauriSettingsGateway } from "@/infrastructure/transport/tauri/settingsGateway";
import { createTauriSkillsGateway } from "@/infrastructure/transport/tauri/skillsGateway";
import { createTauriSprintGateway } from "@/infrastructure/transport/tauri/sprintGateway";
import { createTauriSystemGateway } from "@/infrastructure/transport/tauri/systemGateway";
import { createTauriTerminalGateway } from "@/infrastructure/transport/tauri/terminalGateway";

export type Gateways = {
  appUpdate: AppUpdateGateway;
  system: SystemGateway;
  doctor: DoctorGateway;
  agent: AgentGateway;
  agentSession: AgentSessionGateway;
  project: ProjectGateway;
  projectFiles: ProjectFilesGateway;
  board: BoardGateway;
  cardOrchestration: CardOrchestrationGateway;
  git: GitGateway;
  journal: JournalGateway;
  terminal: TerminalGateway;
  sprint: SprintGateway;
  knowledge: KnowledgeGateway;
  rag: RagGateway;
  mcp: McpGateway;
  flow: FlowGateway;
  settings: SettingsGateway;
  skills: SkillsGateway;
  quality: QualityGateway;
  readModel: ReadModelGateway;
  devices: DevicesGateway;
  notifications: NotificationsGateway;
};

/** True when running inside the Tauri webview. */
export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" && ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

/** Picks the transport for the current runtime. */
export function selectTransport(): TransportKind {
  return isTauriRuntime() ? "tauri_ipc" : "http";
}

export type GatewayOptions = {
  /** Set from `is_app_updater_configured` when running inside the Tauri shell. */
  appUpdaterConfigured?: boolean;
};

/** Wires infrastructure adapters for the active transport. */
export function createGateways(
  kind: TransportKind = selectTransport(),
  options: GatewayOptions = {},
): Gateways {
  if (kind === "tauri_ipc") {
    return {
      appUpdate: createTauriAppUpdateGateway(kind, options.appUpdaterConfigured ?? false),
      system: createTauriSystemGateway(kind),
      doctor: createTauriDoctorGateway(kind),
      agent: createTauriAgentGateway(kind),
      agentSession: createTauriAgentSessionGateway(kind),
      project: createTauriProjectGateway(kind),
      projectFiles: createTauriProjectFilesGateway(kind),
      board: createTauriBoardGateway(kind),
      cardOrchestration: createTauriCardOrchestrationGateway(kind),
      git: createTauriGitGateway(kind),
      journal: createTauriJournalGateway(kind),
      terminal: createTauriTerminalGateway(kind),
      sprint: createTauriSprintGateway(kind),
      knowledge: createTauriKnowledgeGateway(kind),
      rag: createTauriRagGateway(kind),
      mcp: createTauriMcpGateway(kind),
      flow: createTauriFlowGateway(kind),
      settings: createTauriSettingsGateway(kind),
      skills: createTauriSkillsGateway(kind),
      quality: createTauriQualityGateway(kind),
      readModel: createTauriReadModelGateway(kind),
      devices: createTauriDevicesGateway(kind),
      notifications: createTauriNotificationsGateway(kind),
    };
  }
  return {
    appUpdate: createHttpAppUpdateGateway(kind),
    system: createHttpSystemGateway(kind),
    doctor: createHttpDoctorGateway(kind),
    agent: createHttpAgentGateway(kind),
    agentSession: createHttpAgentSessionGateway(kind),
    project: createHttpProjectGateway(kind),
    projectFiles: createHttpProjectFilesGateway(kind),
    board: createHttpBoardGateway(kind),
    cardOrchestration: createHttpCardOrchestrationGateway(kind),
    git: createHttpGitGateway(kind),
    journal: createHttpJournalGateway(kind),
    terminal: createHttpTerminalGateway(kind),
    sprint: createHttpSprintGateway(kind),
    knowledge: createHttpKnowledgeGateway(kind),
    rag: createHttpRagGateway(kind),
    mcp: createHttpMcpGateway(kind),
    flow: createHttpFlowGateway(kind),
    settings: createHttpSettingsGateway(kind),
    skills: createHttpSkillsGateway(kind),
    quality: createHttpQualityGateway(kind),
    readModel: createHttpReadModelGateway(kind),
    devices: createHttpDevicesGateway(kind),
    notifications: createHttpNotificationsGateway(kind),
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
