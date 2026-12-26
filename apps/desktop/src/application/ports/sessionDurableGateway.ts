import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  RewindMode,
  RewindPreview,
  SessionBehavior,
  SessionCheckpoint,
  SessionHealth,
  SideChatMessage,
} from "@/domain/sessionDurable/sessionDurable";

/** Port for durable session checkpoints, rewind, side chat, and behavior. */
export interface SessionDurableGateway {
  readonly kind: TransportKind;
  listCheckpoints(sessionId: string): Promise<SessionCheckpoint[]>;
  createCheckpoint(sessionId: string, label?: string | null): Promise<SessionCheckpoint>;
  previewRewind(sessionId: string, checkpointId: string): Promise<RewindPreview>;
  executeRewind(sessionId: string, checkpointId: string, mode: RewindMode): Promise<void>;
  listSideChatMessages(sessionId: string): Promise<SideChatMessage[]>;
  sendSideChatMessage(sessionId: string, content: string): Promise<SideChatMessage[]>;
  getSessionHealth(sessionId: string, stopping?: boolean): Promise<SessionHealth>;
  getSessionBehavior(sessionId: string): Promise<SessionBehavior>;
  updateSessionBehavior(sessionId: string, behavior: SessionBehavior): Promise<SessionBehavior>;
}
