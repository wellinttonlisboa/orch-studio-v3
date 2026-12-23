import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { AgentCapabilityProfile, CapabilitySource } from "@/domain/agent/capabilityProfile";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type {
  AgentCapabilitiesDto,
  AgentCapabilityProfileDto,
  DetectedAgentDto_Serialize,
  InstalledAgentsSnapshotDto_Serialize,
} from "@/infrastructure/generated/bindings";

export function mapAgentCapabilities(dto: AgentCapabilitiesDto): AgentCapabilities {
  return {
    hooks: dto.hooks,
    tokenStream: dto.token_stream,
    terminal: dto.terminal,
    ruleSync: dto.rule_sync,
    mcp: dto.mcp,
    headless: dto.headless,
  };
}

function mapCapabilitySource(raw: string): CapabilitySource {
  if (raw === "probed") {
    return "probed";
  }
  return "declared_fallback";
}

export function mapCapabilityProfile(dto: AgentCapabilityProfileDto): AgentCapabilityProfile {
  return {
    capabilities: mapAgentCapabilities(dto.capabilities),
    source: mapCapabilitySource(dto.source),
    probedAt: dto.probed_at ?? null,
  };
}

export function mapDetectedAgent(dto: DetectedAgentDto_Serialize): DetectedAgent {
  return {
    kind: dto.kind,
    displayName: dto.display_name,
    executablePath: dto.executable_path,
    version: dto.version,
    installed: dto.installed,
    capabilityProfile: mapCapabilityProfile(dto.capability_profile),
  };
}

export function mapInstalledAgentsSnapshot(
  dto: InstalledAgentsSnapshotDto_Serialize,
): InstalledAgentsSnapshot {
  return {
    detectedAt: dto.detected_at,
    agents: dto.agents.map(mapDetectedAgent),
  };
}
