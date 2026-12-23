import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands, events } from "@/infrastructure/generated/bindings";
import {
  mapHookInstallReport,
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
    async inspectAgentHooks(projectId, agentKind = null) {
      const report = await commands.inspectAgentHooks(projectId, agentKind ?? null);
      return mapHookInstallReport(report);
    },
    async installAgentHooks(projectId, agentKind = null) {
      const report = await commands.installAgentHooks(projectId, agentKind ?? null);
      return mapHookInstallReport(report);
    },
    async removeAgentHooks(projectId, agentKind = null) {
      const report = await commands.removeAgentHooks(projectId, agentKind ?? null);
      return mapHookInstallReport(report);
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
