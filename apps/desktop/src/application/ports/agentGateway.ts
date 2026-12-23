import type { TransportKind } from "@/application/ports/systemGateway";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type { RuleSyncReport } from "@/domain/agent/ruleSyncReport";

/** Port for agent discovery. */
export interface AgentGateway {
  readonly kind: TransportKind;
  detectInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  rescanInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  syncAgentRules(projectId: string, agentKind?: string | null): Promise<RuleSyncReport>;
  /** Desktop transport emits when background scans detect changes. */
  subscribeAgentsChanged(onChange: () => void): () => void;
}
