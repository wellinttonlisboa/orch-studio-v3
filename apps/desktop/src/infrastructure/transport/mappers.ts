import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import type { Project } from "@/domain/project/project";
import type { SystemHealth } from "@/domain/system/health";
import type {
  AgentCapabilitiesDto,
  DetectedAgentDto_Serialize,
  ProjectDto,
  SystemHealthDto,
} from "@/infrastructure/generated/bindings";

export function mapSystemHealth(dto: SystemHealthDto): SystemHealth {
  return {
    version: dto.version,
    status: dto.status,
    checkedAt: dto.checked_at,
  };
}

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

export function mapProject(dto: ProjectDto): Project {
  return {
    id: dto.id,
    displayName: dto.display_name,
    path: dto.path,
  };
}
