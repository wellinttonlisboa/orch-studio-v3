import type {
  RewindFileChange,
  RewindMode,
  RewindPreview,
  SessionBehavior,
  SessionCheckpoint,
  SessionHealth,
  SessionHealthState,
  SessionInputMode,
  SideChatMessage,
} from "@/domain/sessionDurable/sessionDurable";
import type {
  RewindFileChangeDto,
  RewindPreviewDto,
  SessionBehaviorDto,
  SessionCheckpointDto,
  SessionHealthDto,
  SideChatMessageDto,
} from "@/infrastructure/generated/bindings";
import { mapAgentSessionMessage } from "@/infrastructure/transport/mappers/agentSessionMapper";

function mapHealthState(token: string): SessionHealthState {
  switch (token) {
    case "quiet":
      return "quiet";
    case "stalled":
      return "stalled";
    case "stopping":
      return "stopping";
    default:
      return "healthy";
  }
}

function mapInputMode(token: string): SessionInputMode {
  return token === "queue" ? "queue" : "steer";
}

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

export function mapSessionHealth(dto: SessionHealthDto): SessionHealth {
  return {
    health: mapHealthState(dto.health),
  };
}

export function mapSessionBehavior(dto: SessionBehaviorDto): SessionBehavior {
  return {
    quietAfterSecs: dto.quiet_after_secs,
    stopGraceSecs: dto.stop_grace_secs,
    inputMode: mapInputMode(dto.input_mode),
  };
}

export function toSessionBehaviorDto(behavior: SessionBehavior): SessionBehaviorDto {
  return {
    quiet_after_secs: behavior.quietAfterSecs,
    stop_grace_secs: behavior.stopGraceSecs,
    input_mode: behavior.inputMode,
  };
}

export function toRewindSessionBody(mode: RewindMode): { mode: string } {
  return { mode };
}
