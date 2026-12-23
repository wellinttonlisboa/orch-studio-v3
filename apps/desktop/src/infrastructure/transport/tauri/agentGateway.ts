import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapDetectedAgent } from "@/infrastructure/transport/mappers/agentMapper";

export function createTauriAgentGateway(kind: TransportKind): AgentGateway {
  return {
    kind,
    async detectInstalledAgents() {
      const agents = await commands.detectInstalledAgents();
      return agents.map(mapDetectedAgent);
    },
  };
}
