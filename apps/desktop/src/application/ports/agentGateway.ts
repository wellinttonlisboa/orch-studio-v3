import type { TransportKind } from "@/application/ports/systemGateway";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";

/** Port for agent discovery. */
export interface AgentGateway {
  readonly kind: TransportKind;
  detectInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  rescanInstalledAgents(): Promise<InstalledAgentsSnapshot>;
  /** Desktop transport emits when background scans detect changes. */
  subscribeAgentsChanged(onChange: () => void): () => void;
}
