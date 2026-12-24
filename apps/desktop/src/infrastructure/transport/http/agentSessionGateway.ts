import type { AgentSessionGateway } from "@/application/ports/agentSessionGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentSessionDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapAgentSession } from "@/infrastructure/transport/mappers/agentSessionMapper";

function sessionsBase(projectId: string, baseUrl: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agent-sessions`, baseUrl);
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
    async createAgentSession(projectId, title, providerSlug) {
      const dto = await postJson<AgentSessionDto>(sessionsBase(projectId, baseUrl), {
        title,
        provider_slug: providerSlug,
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
    async sendAgentSessionMessage(projectId, sessionId, content) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/messages`,
        { content },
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
  };
}
