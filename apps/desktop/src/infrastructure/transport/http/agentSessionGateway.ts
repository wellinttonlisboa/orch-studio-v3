import type { AgentSessionGateway, SessionAgent } from "@/application/ports/agentSessionGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AgentRunSummaryDto,
  AgentSessionDto,
  CloseSessionCopyBody,
  SessionCopyChangesDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getFile,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAgentRunSummary,
  mapFileChange,
} from "@/infrastructure/transport/mappers/agentRunMapper";
import { mapAgentSession } from "@/infrastructure/transport/mappers/agentSessionMapper";
import { toAttachmentBody } from "@/infrastructure/transport/mappers/attachmentMapper";

function sessionsBase(projectId: string, baseUrl: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/agent-sessions`, baseUrl);
}

function copyUrl(sessionId: string, baseUrl: string): string {
  return apiUrl(`/api/agent-sessions/${encodeURIComponent(sessionId)}/copy`, baseUrl);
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
    async createAgentSession(projectId, title, agent, separateCopy) {
      const dto = await postJson<AgentSessionDto>(sessionsBase(projectId, baseUrl), {
        title,
        ...toAgentBody(agent),
        separate_copy: separateCopy,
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
    async sendAgentSessionMessage(projectId, sessionId, message, agent) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/messages`,
        {
          content: message.content,
          attachments: message.attachments.map(toAttachmentBody),
          ...toAgentBody(agent),
        },
      );
      return mapAgentSession(dto);
    },
    readImage(projectId, sessionId, imageId) {
      const session = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`;
      return getFile(`${session}/images/${encodeURIComponent(imageId)}`);
    },
    async sumUpAgentSession(projectId, sessionId) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/sum-up`,
        {},
      );
      return mapAgentSession(dto);
    },
    async learn(projectId, sessionId) {
      const session = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`;
      return mapAgentSession(await postJson<AgentSessionDto>(`${session}/learn`, {}));
    },
    async writeHandOff(projectId, sessionId) {
      const session = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`;
      return mapAgentSession(await postJson<AgentSessionDto>(`${session}/hand-off`, {}));
    },
    async continueElsewhere(projectId, sessionId, { title, content, agent }) {
      const session = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}`;
      const body = { title, content, ...toAgentBody(agent) };
      return mapAgentSession(await postJson<AgentSessionDto>(`${session}/continue`, body));
    },
    async stopAgentSession(projectId, sessionId) {
      const dto = await postJson<AgentSessionDto>(
        `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/stop`,
        {},
      );
      return mapAgentSession(dto);
    },
    async getCopyChanges(sessionId) {
      const dto = await getJson<SessionCopyChangesDto>(copyUrl(sessionId, baseUrl));
      const files = dto.files.map(mapFileChange);
      return { files, commits: dto.commits, isMerging: dto.is_merging };
    },
    async closeCopy(sessionId, bring) {
      const body: CloseSessionCopyBody = { bring };
      await postJson(`${copyUrl(sessionId, baseUrl)}/close`, body);
    },
    async listRuns(projectId, sessionId) {
      const url = `${sessionsBase(projectId, baseUrl)}/${encodeURIComponent(sessionId)}/runs`;
      return (await getJson<AgentRunSummaryDto[]>(url)).map(mapAgentRunSummary);
    },
  };
}
