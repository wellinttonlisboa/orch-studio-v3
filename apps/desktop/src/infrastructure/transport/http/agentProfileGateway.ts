import type { AgentProfileGateway } from "@/application/ports/agentProfileGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { StageAgentsDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  deleteJsonBody,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  type AgentProfileDtoWire,
  type EffectiveAgentProfileDtoWire,
  mapAgentProfile,
  mapEffectiveAgentProfile,
  mapProviderCatalog,
  type ProviderModelCatalogDtoWire,
  toAgentProfileBody,
} from "@/infrastructure/transport/mappers/agentProfileMapper";
import {
  mapStageAgents,
  toStageAgentsBody,
} from "@/infrastructure/transport/mappers/stageAgentsMapper";

function stageAgentsPath(projectId: string | null): string {
  return projectId
    ? `/api/v3/projects/${encodeURIComponent(projectId)}/stage-agents`
    : "/api/v3/stage-agents";
}

export function createHttpAgentProfileGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentProfileGateway {
  return {
    kind,
    async listAgentProfiles() {
      const dtos = await getJson<AgentProfileDtoWire[]>(apiUrl("/api/v3/agent-profiles", baseUrl));
      return dtos.map(mapAgentProfile);
    },
    async createAgentProfile(profile) {
      const dto = await postJson<AgentProfileDtoWire>(
        apiUrl("/api/v3/agent-profiles", baseUrl),
        toAgentProfileBody(profile),
      );
      return mapAgentProfile(dto);
    },
    async updateAgentProfile(profile) {
      const dto = await putJson<AgentProfileDtoWire>(
        apiUrl(`/api/v3/agent-profiles/${encodeURIComponent(profile.slug)}`, baseUrl),
        toAgentProfileBody(profile),
      );
      return mapAgentProfile(dto);
    },
    async deleteAgentProfile(slug) {
      await deleteJson(apiUrl(`/api/v3/agent-profiles/${encodeURIComponent(slug)}`, baseUrl));
    },
    async listProjectAgentProfiles(projectId) {
      const dtos = await getJson<EffectiveAgentProfileDtoWire[]>(
        apiUrl(`/api/v3/projects/${encodeURIComponent(projectId)}/agent-profiles`, baseUrl),
      );
      return dtos.map(mapEffectiveAgentProfile);
    },
    async saveProjectAgentOverride(projectId, slug, patch) {
      const body = {
        provider_id: patch.providerId ?? null,
        model_id: patch.modelId ?? null,
        reasoning_effort: patch.reasoningEffort ?? null,
        permission_ceiling: patch.permissionCeiling ?? null,
        stage_bindings: patch.stageBindings ?? null,
        skill_ids: patch.skillIds ?? null,
        allowed_mcp_servers: patch.allowedMcpServers ?? null,
        system_instructions: patch.systemInstructions ?? null,
      };
      const dto = await putJson<EffectiveAgentProfileDtoWire>(
        apiUrl(
          `/api/v3/projects/${encodeURIComponent(projectId)}/agent-profiles/${encodeURIComponent(slug)}/override`,
          baseUrl,
        ),
        body,
      );
      return mapEffectiveAgentProfile(dto);
    },
    async clearProjectAgentOverride(projectId, slug) {
      const dto = await deleteJsonBody<EffectiveAgentProfileDtoWire>(
        apiUrl(
          `/api/v3/projects/${encodeURIComponent(projectId)}/agent-profiles/${encodeURIComponent(slug)}/override`,
          baseUrl,
        ),
      );
      return mapEffectiveAgentProfile(dto);
    },
    async listProviderModelCatalog() {
      const dtos = await getJson<ProviderModelCatalogDtoWire[]>(
        apiUrl("/api/v3/providers/models", baseUrl),
      );
      return dtos.map(mapProviderCatalog);
    },
    async getStageAgents(projectId) {
      const dto = await getJson<StageAgentsDto>(apiUrl(stageAgentsPath(projectId), baseUrl));
      return mapStageAgents(dto);
    },
    async saveStageAgents(projectId, agents) {
      const dto = await putJson<StageAgentsDto>(
        apiUrl(stageAgentsPath(projectId), baseUrl),
        toStageAgentsBody(agents),
      );
      return mapStageAgents(dto);
    },
  };
}
