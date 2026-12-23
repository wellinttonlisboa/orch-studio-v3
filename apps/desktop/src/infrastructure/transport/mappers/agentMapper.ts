import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import type {
  AgentCapabilitiesDto,
  DetectedAgentDto_Serialize,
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

export function mapDetectedAgent(dto: DetectedAgentDto_Serialize): DetectedAgent {
  return {
    kind: dto.kind,
    displayName: dto.display_name,
    executablePath: dto.executable_path,
    version: dto.version,
    installed: dto.installed,
    capabilities: mapAgentCapabilities(dto.capabilities),
  };
}
