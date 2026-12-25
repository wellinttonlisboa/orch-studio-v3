import type { AgentProfile, EffectiveAgentProfile } from "@/domain/agentProfile/agentProfile";
import type { ModelEntry, ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";

export type AgentProfileDtoWire = {
  id: string;
  slug: string;
  name: string;
  role: string;
  provider_id: string;
  model_id: string;
  reasoning_effort: string;
  permission_ceiling: string;
  stage_bindings: string[];
  skill_ids: string[];
  allowed_mcp_servers: string[];
  system_instructions: string | null;
  is_builtin: boolean;
};

export type EffectiveAgentProfileDtoWire = {
  profile: AgentProfileDtoWire;
  source: string;
};

export type ModelEntryDtoWire = {
  model_id: string;
  label: string;
  supported_reasoning_efforts: string[];
};

export type ProviderModelCatalogDtoWire = {
  provider_id: string;
  provider_label: string;
  models: ModelEntryDtoWire[];
};

export function mapAgentProfile(dto: AgentProfileDtoWire): AgentProfile {
  return {
    id: dto.id,
    slug: dto.slug,
    name: dto.name,
    role: dto.role,
    providerId: dto.provider_id,
    modelId: dto.model_id,
    reasoningEffort: dto.reasoning_effort,
    permissionCeiling: dto.permission_ceiling,
    stageBindings: dto.stage_bindings,
    skillIds: dto.skill_ids,
    allowedMcpServers: dto.allowed_mcp_servers,
    systemInstructions: dto.system_instructions,
    isBuiltin: dto.is_builtin,
  };
}

export function toAgentProfileBody(profile: AgentProfile) {
  return {
    slug: profile.slug,
    name: profile.name,
    role: profile.role,
    provider_id: profile.providerId,
    model_id: profile.modelId,
    reasoning_effort: profile.reasoningEffort,
    permission_ceiling: profile.permissionCeiling,
    stage_bindings: profile.stageBindings,
    skill_ids: profile.skillIds,
    allowed_mcp_servers: profile.allowedMcpServers,
    system_instructions: profile.systemInstructions,
  };
}

export function mapEffectiveAgentProfile(dto: EffectiveAgentProfileDtoWire): EffectiveAgentProfile {
  const source = dto.source === "project_override" ? "project_override" : "inherited";
  return { profile: mapAgentProfile(dto.profile), source };
}

export function mapProviderCatalog(dto: ProviderModelCatalogDtoWire): ProviderModelCatalog {
  return {
    providerId: dto.provider_id,
    providerLabel: dto.provider_label,
    models: dto.models.map(mapModelEntry),
  };
}

function mapModelEntry(dto: ModelEntryDtoWire): ModelEntry {
  return {
    modelId: dto.model_id,
    label: dto.label,
    supportedReasoningEfforts: dto.supported_reasoning_efforts,
  };
}
