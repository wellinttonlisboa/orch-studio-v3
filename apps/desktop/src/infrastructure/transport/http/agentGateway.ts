import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { InstalledAgentsSnapshotDto_Serialize } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapInstalledAgentsSnapshot } from "@/infrastructure/transport/mappers/agentMapper";

export function createHttpAgentGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentGateway {
  return {
    kind,
    async detectInstalledAgents() {
      const snapshot = await getJson<InstalledAgentsSnapshotDto_Serialize>(
        apiUrl("/api/agents/detected", baseUrl),
      );
      return mapInstalledAgentsSnapshot(snapshot);
    },
    async rescanInstalledAgents() {
      const snapshot = await postJson<InstalledAgentsSnapshotDto_Serialize>(
        apiUrl("/api/agents/rescan", baseUrl),
        {},
      );
      return mapInstalledAgentsSnapshot(snapshot);
    },
    subscribeAgentsChanged(_onChange) {
      return () => {};
    },
  };
}
