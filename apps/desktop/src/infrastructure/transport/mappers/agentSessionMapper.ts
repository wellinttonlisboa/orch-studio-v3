import type { AgentSession, AgentSessionMessage } from "@/domain/agentSession/agentSession";
import type { AgentSessionDto, AgentSessionMessageDto } from "@/infrastructure/generated/bindings";

export function mapAgentSessionMessage(dto: AgentSessionMessageDto): AgentSessionMessage {
  return {
    role: dto.role,
    content: dto.content,
    createdAtUnixMs: dto.created_at_unix_ms,
  };
}

export function mapAgentSession(dto: AgentSessionDto): AgentSession {
  return {
    id: dto.id,
    projectId: dto.project_id,
    title: dto.title,
    providerSlug: dto.provider_slug,
    status: dto.status,
    messages: dto.messages.map(mapAgentSessionMessage),
    createdAtUnixMs: dto.created_at_unix_ms,
    updatedAtUnixMs: dto.updated_at_unix_ms,
  };
}
