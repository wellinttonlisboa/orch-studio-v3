import type { AgentGateway } from "@/application/ports/agentGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  HookInstallReportDto,
  InstalledAgentsSnapshotDto_Serialize,
  RuleSyncReportDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapHookInstallReport,
  mapInstalledAgentsSnapshot,
  mapRuleSyncReport,
} from "@/infrastructure/transport/mappers/agentMapper";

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
    async syncAgentRules(projectId, agentKind = null) {
      const report = await postJson<RuleSyncReportDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agents/sync-rules`, baseUrl),
        { agent_kind: agentKind },
      );
      return mapRuleSyncReport(report);
    },
    async inspectAgentHooks(projectId, agentKind = null) {
      const query = agentKind ? `?agent_kind=${encodeURIComponent(agentKind)}` : "";
      const entries = await getJson<HookInstallReportDto["entries"]>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agents/hooks${query}`, baseUrl),
      );
      return mapHookInstallReport({ project_id: projectId, entries });
    },
    async installAgentHooks(projectId, agentKind = null) {
      const report = await postJson<HookInstallReportDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agents/hooks/install`, baseUrl),
        { agent_kind: agentKind },
      );
      return mapHookInstallReport(report);
    },
    async removeAgentHooks(projectId, agentKind = null) {
      const report = await postJson<HookInstallReportDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agents/hooks/remove`, baseUrl),
        { agent_kind: agentKind },
      );
      return mapHookInstallReport(report);
    },
    subscribeAgentsChanged(_onChange) {
      return () => {};
    },
  };
}
