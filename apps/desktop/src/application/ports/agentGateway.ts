import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentUpdates } from "@/domain/agent/agentUpdate";
import type { HookInstallReport } from "@/domain/agent/hookInstallReport";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type { RuleSyncReport } from "@/domain/agent/ruleSyncReport";

/** Port for agent discovery. */
export interface AgentGateway {
  readonly kind: TransportKind;
  detectInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  rescanInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  /** Newest version of each installed CLI, as it was asked not long ago. */
  getAgentUpdates(): Promise<AgentUpdates>;
  /** Looks at this computer and asks for the versions again. */
  checkAgentUpdates(): Promise<AgentUpdates>;
  /** Begins as soon as nobody works with the CLI. */
  askAgentUpdate(agentKind: string): Promise<AgentUpdates>;
  /** Gives up one that did not begin, or puts away one that failed. */
  giveUpAgentUpdate(agentKind: string): Promise<AgentUpdates>;
  syncAgentRules(projectId: string, agentKind?: string | null): Promise<RuleSyncReport>;
  inspectAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  installAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  removeAgentHooks(projectId: string, agentKind?: string | null): Promise<HookInstallReport>;
  /** Desktop transport emits when background scans detect changes. */
  subscribeAgentsChanged(onChange: () => void): () => void;
}
