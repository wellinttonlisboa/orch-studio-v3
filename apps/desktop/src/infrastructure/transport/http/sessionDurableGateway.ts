import type { SessionDurableGateway } from "@/application/ports/sessionDurableGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { RewindMode, SessionBehavior } from "@/domain/sessionDurable/sessionDurable";
import type {
  RewindPreviewDto,
  SessionBehaviorDto,
  SessionCheckpointDto,
  SessionHealthDto,
  SideChatMessageDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapRewindPreview,
  mapSessionBehavior,
  mapSessionCheckpoint,
  mapSessionHealth,
  mapSideChatMessage,
  toRewindSessionBody,
  toSessionBehaviorDto,
} from "@/infrastructure/transport/mappers/sessionDurableMapper";

function sessionBase(sessionId: string, baseUrl: string): string {
  return apiUrl(`/api/agent-sessions/${encodeURIComponent(sessionId)}`, baseUrl);
}

export function createHttpSessionDurableGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SessionDurableGateway {
  return {
    kind,
    async listCheckpoints(sessionId) {
      const dto = await getJson<SessionCheckpointDto[]>(
        `${sessionBase(sessionId, baseUrl)}/checkpoints`,
      );
      return dto.map(mapSessionCheckpoint);
    },
    async createCheckpoint(sessionId, label) {
      const dto = await postJson<SessionCheckpointDto>(
        `${sessionBase(sessionId, baseUrl)}/checkpoints`,
        { label: label ?? null },
      );
      return mapSessionCheckpoint(dto);
    },
    async previewRewind(sessionId, checkpointId) {
      const dto = await postJson<RewindPreviewDto>(
        `${sessionBase(sessionId, baseUrl)}/checkpoints/${encodeURIComponent(checkpointId)}/preview-rewind`,
        {},
      );
      return mapRewindPreview(dto);
    },
    async executeRewind(sessionId, checkpointId, mode: RewindMode) {
      await postJson(
        `${sessionBase(sessionId, baseUrl)}/checkpoints/${encodeURIComponent(checkpointId)}/rewind`,
        toRewindSessionBody(mode),
      );
    },
    async listSideChatMessages(sessionId) {
      const dto = await getJson<SideChatMessageDto[]>(
        `${sessionBase(sessionId, baseUrl)}/side-chats/messages`,
      );
      return dto.map(mapSideChatMessage);
    },
    async sendSideChatMessage(sessionId, content) {
      const dto = await postJson<SideChatMessageDto[]>(
        `${sessionBase(sessionId, baseUrl)}/side-chats/messages`,
        { content },
      );
      return dto.map(mapSideChatMessage);
    },
    async getSessionHealth(sessionId, stopping) {
      const query = stopping === undefined ? "" : `?stopping=${stopping ? "true" : "false"}`;
      const dto = await getJson<SessionHealthDto>(
        `${sessionBase(sessionId, baseUrl)}/health${query}`,
      );
      return mapSessionHealth(dto);
    },
    async getSessionBehavior(sessionId) {
      const dto = await getJson<SessionBehaviorDto>(`${sessionBase(sessionId, baseUrl)}/behavior`);
      return mapSessionBehavior(dto);
    },
    async updateSessionBehavior(sessionId, behavior: SessionBehavior) {
      const dto = await putJson<SessionBehaviorDto>(
        `${sessionBase(sessionId, baseUrl)}/behavior`,
        toSessionBehaviorDto(behavior),
      );
      return mapSessionBehavior(dto);
    },
  };
}
