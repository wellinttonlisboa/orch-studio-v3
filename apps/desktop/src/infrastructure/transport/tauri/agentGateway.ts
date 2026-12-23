import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands, events } from "@/infrastructure/generated/bindings";
import {
  mapInstalledAgentsSnapshot,
  mapRuleSyncReport,
} from "@/infrastructure/transport/mappers/agentMapper";

export function createTauriAgentGateway(kind: TransportKind): AgentGateway {
  return {
    kind,
    async detectInstalledAgents() {
      const snapshot = await commands.detectInstalledAgents();
      return mapInstalledAgentsSnapshot(snapshot);
    },
    async rescanInstalledAgents() {
      const snapshot = await commands.rescanInstalledAgents();
      return mapInstalledAgentsSnapshot(snapshot);
    },
    async syncAgentRules(projectId, agentKind = null) {
      const report = await commands.syncAgentRules(projectId, agentKind ?? null);
      return mapRuleSyncReport(report);
    },
    subscribeAgentsChanged(onChange) {
      const pending = events.agentsChanged.listen(() => {
        onChange();
      });
      return () => {
        void pending.then((unlisten) => unlisten());
      };
    },
  };
}
