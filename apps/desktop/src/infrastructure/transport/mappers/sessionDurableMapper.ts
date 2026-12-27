import type {
  RewindFileChange,
  RewindMode,
  RewindPreview,
  SessionCheckpoint,
  SideChatMessage,
} from "@/domain/sessionDurable/sessionDurable";
import type {
  RewindFileChangeDto,
  RewindPreviewDto,
  SessionCheckpointDto,
  SideChatMessageDto,
} from "@/infrastructure/generated/bindings";
import { mapAgentSessionMessage } from "@/infrastructure/transport/mappers/agentSessionMapper";

export function mapSessionCheckpoint(dto: SessionCheckpointDto): SessionCheckpoint {
  return {
    id: dto.id,
    sessionId: dto.session_id,
    turnIndex: dto.turn_index,
    label: dto.label,
    gitTreeSha: dto.git_tree_sha ?? null,
    changedFiles: [...dto.changed_files],
    createdAtUnixMs: dto.created_at_unix_ms,
  };
}

export function mapRewindFileChange(dto: RewindFileChangeDto): RewindFileChange {
  return {
    path: dto.path,
    changeKind: dto.change_kind,
  };
}

export function mapRewindPreview(dto: RewindPreviewDto): RewindPreview {
  return {
    messagesToRemove: dto.messages_to_remove.map(mapAgentSessionMessage),
    fileChanges: dto.file_changes.map(mapRewindFileChange),
  };
}

export function mapSideChatMessage(dto: SideChatMessageDto): SideChatMessage {
  return {
    role: dto.role,
    content: dto.content,
    createdAtUnixMs: dto.created_at_unix_ms,
  };
}

export function toRewindSessionBody(mode: RewindMode): { mode: string } {
  return { mode };
}
