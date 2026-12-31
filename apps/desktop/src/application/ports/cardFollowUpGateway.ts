import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardFollowUp, QueueCardFollowUpInput } from "@/domain/chatIde/cardFollowUp";

/** Port for the messages that wait for the agent of a card. */
export interface CardFollowUpGateway {
  readonly kind: TransportKind;
  list(projectId: string, cardId: string): Promise<CardFollowUp[]>;
  queue(projectId: string, cardId: string, input: QueueCardFollowUpInput): Promise<CardFollowUp>;
  rewrite(projectId: string, cardId: string, followUpId: string, content: string): Promise<void>;
  remove(projectId: string, cardId: string, followUpId: string): Promise<void>;
}
