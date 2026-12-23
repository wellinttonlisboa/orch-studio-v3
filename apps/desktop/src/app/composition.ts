import { createContext, createElement, type ReactNode, useContext, useMemo } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { BoardGateway } from "@/application/ports/boardGateway";
import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { FlowGateway } from "@/application/ports/flowGateway";
import type { GitGateway } from "@/application/ports/gitGateway";
import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { McpGateway } from "@/application/ports/mcpGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { QualityGateway } from "@/application/ports/qualityGateway";
import type { RagGateway } from "@/application/ports/ragGateway";
import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { SprintGateway } from "@/application/ports/sprintGateway";
import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpBoardGateway } from "@/infrastructure/transport/http/boardGateway";
import { createHttpDoctorGateway } from "@/infrastructure/transport/http/doctorGateway";
import { createHttpFlowGateway } from "@/infrastructure/transport/http/flowGateway";
import { createHttpGitGateway } from "@/infrastructure/transport/http/gitGateway";
import { createHttpKnowledgeGateway } from "@/infrastructure/transport/http/knowledgeGateway";
import { createHttpMcpGateway } from "@/infrastructure/transport/http/mcpGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpQualityGateway } from "@/infrastructure/transport/http/qualityGateway";
import { createHttpRagGateway } from "@/infrastructure/transport/http/ragGateway";
import { createHttpSettingsGateway } from "@/infrastructure/transport/http/settingsGateway";
import { createHttpSkillsGateway } from "@/infrastructure/transport/http/skillsGateway";
import { createHttpSprintGateway } from "@/infrastructure/transport/http/sprintGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createHttpTerminalGateway } from "@/infrastructure/transport/http/terminalGateway";
import { createTauriAgentGateway } from "@/infrastructure/transport/tauri/agentGateway";
import { createTauriBoardGateway } from "@/infrastructure/transport/tauri/boardGateway";
import { createTauriDoctorGateway } from "@/infrastructure/transport/tauri/doctorGateway";
import { createTauriFlowGateway } from "@/infrastructure/transport/tauri/flowGateway";
import { createTauriGitGateway } from "@/infrastructure/transport/tauri/gitGateway";
import { createTauriKnowledgeGateway } from "@/infrastructure/transport/tauri/knowledgeGateway";
import { createTauriMcpGateway } from "@/infrastructure/transport/tauri/mcpGateway";
import { createTauriProjectGateway } from "@/infrastructure/transport/tauri/projectGateway";
import { createTauriQualityGateway } from "@/infrastructure/transport/tauri/qualityGateway";
import { createTauriRagGateway } from "@/infrastructure/transport/tauri/ragGateway";
import { createTauriSettingsGateway } from "@/infrastructure/transport/tauri/settingsGateway";
import { createTauriSkillsGateway } from "@/infrastructure/transport/tauri/skillsGateway";
import { createTauriSprintGateway } from "@/infrastructure/transport/tauri/sprintGateway";
import { createTauriSystemGateway } from "@/infrastructure/transport/tauri/systemGateway";
import { createTauriTerminalGateway } from "@/infrastructure/transport/tauri/terminalGateway";

export type Gateways = {
  system: SystemGateway;
  doctor: DoctorGateway;
  agent: AgentGateway;
  project: ProjectGateway;
  board: BoardGateway;
  git: GitGateway;
  terminal: TerminalGateway;
  sprint: SprintGateway;
  knowledge: KnowledgeGateway;
  rag: RagGateway;
  mcp: McpGateway;
  flow: FlowGateway;
  settings: SettingsGateway;
  skills: SkillsGateway;
  quality: QualityGateway;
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

/** Wires infrastructure adapters for the active transport. */
export function createGateways(kind: TransportKind = selectTransport()): Gateways {
  if (kind === "tauri_ipc") {
    return {
      system: createTauriSystemGateway(kind),
      doctor: createTauriDoctorGateway(kind),
      agent: createTauriAgentGateway(kind),
      project: createTauriProjectGateway(kind),
      board: createTauriBoardGateway(kind),
      git: createTauriGitGateway(kind),
      terminal: createTauriTerminalGateway(kind),
      sprint: createTauriSprintGateway(kind),
      knowledge: createTauriKnowledgeGateway(kind),
      rag: createTauriRagGateway(kind),
      mcp: createTauriMcpGateway(kind),
      flow: createTauriFlowGateway(kind),
      settings: createTauriSettingsGateway(kind),
      skills: createTauriSkillsGateway(kind),
      quality: createTauriQualityGateway(kind),
    };
  }
  return {
    system: createHttpSystemGateway(kind),
    doctor: createHttpDoctorGateway(kind),
    agent: createHttpAgentGateway(kind),
    project: createHttpProjectGateway(kind),
    board: createHttpBoardGateway(kind),
    git: createHttpGitGateway(kind),
    terminal: createHttpTerminalGateway(kind),
    sprint: createHttpSprintGateway(kind),
    knowledge: createHttpKnowledgeGateway(kind),
    rag: createHttpRagGateway(kind),
    mcp: createHttpMcpGateway(kind),
    flow: createHttpFlowGateway(kind),
    settings: createHttpSettingsGateway(kind),
    skills: createHttpSkillsGateway(kind),
    quality: createHttpQualityGateway(kind),
  };
}

const GatewaysContext = createContext<Gateways | null>(null);

export function GatewaysProvider({ children }: { children: ReactNode }) {
  const gateways = useMemo(() => createGateways(), []);
  return createElement(GatewaysContext.Provider, { value: gateways }, children);
}

export function useGateways(): Gateways {
  const ctx = useContext(GatewaysContext);
  if (!ctx) {
    throw new Error("useGateways must be used within GatewaysProvider");
  }
  return ctx;
}
