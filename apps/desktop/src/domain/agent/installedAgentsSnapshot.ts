import type { DetectedAgent } from "@/domain/agent/detectedAgent";

/** Cached agent detection snapshot from the backend. */
export interface InstalledAgentsSnapshot {
  detectedAt: string;
  agents: DetectedAgent[];
}
