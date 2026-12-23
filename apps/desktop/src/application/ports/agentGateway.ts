import type { TransportKind } from "@/application/ports/systemGateway";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";

/** Port for agent discovery. */
export interface AgentGateway {
  readonly kind: TransportKind;
  detectInstalledAgents(): Promise<DetectedAgent[]>;
}
