import { createContext, createElement, type ReactNode, useContext, useMemo } from "react";
import type { AgentGateway } from "@/application/ports/agentGateway";
import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import { createHttpAgentGateway } from "@/infrastructure/transport/http/agentGateway";
import { createHttpProjectGateway } from "@/infrastructure/transport/http/projectGateway";
import { createHttpSystemGateway } from "@/infrastructure/transport/http/systemGateway";
import { createTauriAgentGateway } from "@/infrastructure/transport/tauri/agentGateway";
import { createTauriProjectGateway } from "@/infrastructure/transport/tauri/projectGateway";
import { createTauriSystemGateway } from "@/infrastructure/transport/tauri/systemGateway";

export type Gateways = {
  system: SystemGateway;
  agent: AgentGateway;
  project: ProjectGateway;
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
      agent: createTauriAgentGateway(kind),
      project: createTauriProjectGateway(kind),
    };
  }
  return {
    system: createHttpSystemGateway(kind),
    agent: createHttpAgentGateway(kind),
    project: createHttpProjectGateway(kind),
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
