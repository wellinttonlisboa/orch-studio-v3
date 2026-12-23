import { createContext, createElement, type ReactNode, useContext, useMemo } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { BoardGateway } from "@/application/ports/boardGateway";
import type { DoctorGateway } from "@/application/ports/doctorGateway";
import type { GitGateway } from "@/application/ports/gitGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type { TerminalGateway } from "@/application/ports/terminalGateway";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpBoardGateway } from "@/infrastructure/transport/http/boardGateway";
import { createHttpDoctorGateway } from "@/infrastructure/transport/http/doctorGateway";
import { createHttpGitGateway } from "@/infrastructure/transport/http/gitGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createHttpTerminalGateway } from "@/infrastructure/transport/http/terminalGateway";
import { createTauriAgentGateway } from "@/infrastructure/transport/tauri/agentGateway";
import { createTauriBoardGateway } from "@/infrastructure/transport/tauri/boardGateway";
import { createTauriDoctorGateway } from "@/infrastructure/transport/tauri/doctorGateway";
import { createTauriGitGateway } from "@/infrastructure/transport/tauri/gitGateway";
import { createTauriProjectGateway } from "@/infrastructure/transport/tauri/projectGateway";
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
