import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { DetectedAgentDto_Serialize } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapDetectedAgent } from "@/infrastructure/transport/mappers/agentMapper";

export function createHttpAgentGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentGateway {
  return {
    kind,
    async detectInstalledAgents() {
      const agents = await getJson<DetectedAgentDto_Serialize[]>(
        apiUrl("/api/agents/detected", baseUrl),
      );
      return agents.map(mapDetectedAgent);
    },
  };
}
