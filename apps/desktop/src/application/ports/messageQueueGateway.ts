import type { TransportKind } from "@/application/ports/systemGateway";
import type { QueueChange } from "@/domain/agentSession/queuedMessage";

/** Port for the messages that wait for the agent of a conversation. */
export interface MessageQueueGateway {
  readonly kind: TransportKind;
  /** Fails when the message already went. */
  change(projectId: string, sessionId: string, change: QueueChange): Promise<void>;
}
