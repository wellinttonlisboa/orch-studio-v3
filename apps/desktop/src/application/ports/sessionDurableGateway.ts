import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  RewindMode,
  RewindPreview,
  SessionCheckpoint,
  SideChatMessage,
} from "@/domain/sessionDurable/sessionDurable";

/** Port for durable session checkpoints, rewind, and notes. */
export interface SessionDurableGateway {
  readonly kind: TransportKind;
  listCheckpoints(sessionId: string): Promise<SessionCheckpoint[]>;
  createCheckpoint(sessionId: string, label?: string | null): Promise<SessionCheckpoint>;
  previewRewind(sessionId: string, checkpointId: string): Promise<RewindPreview>;
  executeRewind(sessionId: string, checkpointId: string, mode: RewindMode): Promise<void>;
  listSideChatMessages(sessionId: string): Promise<SideChatMessage[]>;
  sendSideChatMessage(sessionId: string, content: string): Promise<SideChatMessage[]>;
}
