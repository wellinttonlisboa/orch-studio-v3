import type { AgentSessionGateway, SessionAgent } from "@/application/ports/agentSessionGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunSummaryDto, AgentSessionDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapAgentRunSummary } from "@/infrastructure/transport/mappers/agentRunMapper";
import { mapAgentSession } from "@/infrastructure/transport/mappers/agentSessionMapper";

function sessionsBase(projectId: string, baseUrl: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agent-sessions`, baseUrl);
}

function toAgentBody({ providerSlug, permission }: SessionAgent) {
  return { provider_slug: providerSlug, permission_ceiling: permission };
}

export function createHttpAgentSessionGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): AgentSessionGateway {
  return {
    kind,
    async listAgentSessions(projectId) {
      const dto = await getJson<AgentSessionDto[]>(sessionsBase(projectId, baseUrl));
      return dto.map(mapAgentSession);
    },
    async createAgentSession(projectId, title, agent) {
      const dto = await postJson<AgentSessionDto>(sessionsBase(projectId, baseUrl), {
        title,
        ...toAgentBody(agent),
      });
      return mapAgentSession(dto);
    },
    async getAgentSession(projectId, sessionId) {
      const dto = await getJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`,
      );
      return mapAgentSession(dto);
    },
    async deleteAgentSession(projectId, sessionId) {
      await deleteJson(`${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`);
    },
    async sendAgentSessionMessage(projectId, sessionId, content, agent) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/messages`,
        { content, ...toAgentBody(agent) },
      );
      return mapAgentSession(dto);
    },
    async stopAgentSession(projectId, sessionId) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/stop`,
        {},
      );
      return mapAgentSession(dto);
    },
    async listRuns(projectId, sessionId) {
      const url = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/runs`;
      return (await getJson<AgentRunSummaryDto[]>(url)).map(mapAgentRunSummary);
    },
  };
}
