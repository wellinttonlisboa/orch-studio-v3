import type {
  AgentInstaller,
  AgentStanding,
  AgentUpdate,
  AgentUpdates,
} from "@/domain/agent/agentUpdate";
import type { AgentCapabilities } from "@/domain/agent/capabilities";
import type { AgentCapabilityProfile, CapabilitySource } from "@/domain/agent/capabilityProfile";
import type { DetectedAgent } from "@/domain/agent/detectedAgent";
import type { HookInstallReport } from "@/domain/agent/hookInstallReport";
import type { InstalledAgentsSnapshot } from "@/domain/agent/installedAgentsSnapshot";
import type { RuleSyncReport, SyncedRuleAction } from "@/domain/agent/ruleSyncReport";
import type {
  AgentCapabilitiesDto,
  AgentCapabilityProfileDto,
  AgentUpdatesDto,
  DetectedAgentDto,
  HookInstallReportDto,
  InstalledAgentsSnapshotDto,
  RuleSyncReportDto,
  SyncedRuleActionDto,
} from "@/infrastructure/generated/bindings";

export function mapAgentCapabilities(dto: AgentCapabilitiesDto): AgentCapabilities {
  return {
    hooks: dto.hooks,
    tokenStream: dto.token_stream,
    terminal: dto.terminal,
    ruleSync: dto.rule_sync,
    mcp: dto.mcp,
    headless: dto.headless,
    images: dto.images,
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

export function mapDetectedAgent(dto: DetectedAgentDto): DetectedAgent {
  return {
    kind: dto.kind,
    displayName: dto.display_name,
    executablePath: dto.executable_path ?? null,
    version: dto.version ?? null,
    installed: dto.installed,
    capabilityProfile: mapCapabilityProfile(dto.capability_profile),
  };
}

export function mapInstalledAgentsSnapshot(
  dto: InstalledAgentsSnapshotDto,
): InstalledAgentsSnapshot {
  return {
    detectedAt: dto.detected_at,
    agents: dto.agents.map(mapDetectedAgent),
  };
}

export function mapAgentUpdates(dto: AgentUpdatesDto): AgentUpdates {
  return {
    checkedAtUnixMs: dto.checked_at_unix_ms ?? null,
    agents: dto.agents.map((own) => ({
      kind: own.kind,
      installer: own.installer as AgentInstaller,
      installed: own.installed ?? null,
      latest: own.latest ?? null,
      standing: own.standing as AgentStanding["standing"],
      command: own.command ?? null,
      updatesHere: own.updates_here,
      atWork: own.at_work,
      update: own.update
        ? {
            state: own.update.state as AgentUpdate["state"],
            failure: own.update.failure ?? null,
            output: own.update.output,
          }
        : null,
    })),
  };
}

function mapSyncedRuleAction(raw: SyncedRuleActionDto): SyncedRuleAction {
  return raw === "written" ? "written" : "unchanged";
}

export function mapHookInstallReport(dto: HookInstallReportDto): HookInstallReport {
  return {
    projectId: dto.project_id,
    entries: dto.entries.map((entry) => ({
      kind: entry.kind,
      installed: entry.installed,
      errors: entry.errors,
      files: entry.files.map((file) => ({
        relativePath: file.relative_path,
        action: file.action,
      })),
    })),
  };
}

export function mapRuleSyncReport(dto: RuleSyncReportDto): RuleSyncReport {
  return {
    projectId: dto.project_id,
    entries: dto.entries.map((entry) => ({
      kind: entry.kind,
      written: entry.written.map((file) => ({
        relativePath: file.relative_path,
        action: mapSyncedRuleAction(file.action),
      })),
      unchanged: entry.unchanged.map((file) => ({
        relativePath: file.relative_path,
        action: mapSyncedRuleAction(file.action),
      })),
      errors: entry.errors,
    })),
  };
}
