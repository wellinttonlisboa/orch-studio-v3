import type { AgentSession, AgentSessionMessage } from "@/domain/agentSession/agentSession";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";
import type { AgentSessionDto, AgentSessionMessageDto } from "@/infrastructure/generated/bindings";
import { mapAgentRunSnapshot } from "@/infrastructure/transport/mappers/agentRunMapper";
import { mapAttachment } from "@/infrastructure/transport/mappers/attachmentMapper";
import { mapKnownPiece } from "@/infrastructure/transport/mappers/knowledgeMapper";

export function mapAgentSessionMessage(dto: AgentSessionMessageDto): AgentSessionMessage {
  return {
    role: dto.role,
    content: dto.content,
    createdAtUnixMs: dto.created_at_unix_ms,
    runId: dto.run_id ?? null,
    attachments: dto.attachments.map(mapAttachment),
    recalled: dto.recalled.map(mapKnownPiece),
  };
}

export function mapAgentSession(dto: AgentSessionDto): AgentSession {
  return {
    id: dto.id,
    projectId: dto.project_id,
    title: dto.title,
    providerSlug: dto.provider_slug,
    permission: dto.permission_ceiling as PermissionMode,
    copyBranch: dto.copy_branch ?? null,
    canSumUp: dto.can_sum_up,
    status: dto.status,
    messages: dto.messages.map(mapAgentSessionMessage),
    run: dto.run ? mapAgentRunSnapshot(dto.run) : null,
    queue: dto.queue.map((own) => ({
      id: own.id,
      content: own.content,
      providerSlug: own.provider_slug,
      permission: own.permission_ceiling as PermissionMode,
      attachments: own.attachments.map(mapAttachment),
    })),
    createdAtUnixMs: dto.created_at_unix_ms,
    updatedAtUnixMs: dto.updated_at_unix_ms,
  };
}
