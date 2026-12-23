import type { AgentCapabilities } from "@/domain/agent/capabilities";

/** How capability flags were determined. */
export type CapabilitySource = "probed" | "declared_fallback";

/** Capability flags plus probe metadata. */
export interface AgentCapabilityProfile {
  capabilities: AgentCapabilities;
  source: CapabilitySource;
  probedAt: string | null;
}
