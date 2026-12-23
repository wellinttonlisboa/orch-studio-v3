import type { TransportKind } from "@/application/ports/systemGateway";
import type { HookInstallReport } from "@/domain/agent/hookInstallReport";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type { RuleSyncReport } from "@/domain/agent/ruleSyncReport";

/** Port for agent discovery. */
export interface AgentGateway {
  readonly kind: TransportKind;
  detectInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  rescanInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  syncAgentRules(projectId: string, agentKind?: string | null): Promise<RuleSyncReport>;
  inspectAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  installAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  removeAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  /** Desktop transport emits when background scans detect changes. */
  subscribeAgentsChanged(onChange: () => void): () => void;
}
