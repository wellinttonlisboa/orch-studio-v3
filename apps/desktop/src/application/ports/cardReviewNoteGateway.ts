import type { TransportKind } from "@/application/ports/systemGateway";
import type { AddCardReviewNoteInput, CardReviewNote } from "@/domain/chatIde/cardReviewNote";

/** Port for the inline review notes of a card. */
export interface CardReviewNoteGateway {
  readonly kind: TransportKind;
  list(projectId: string, cardId: string): Promise<CardReviewNote[]>;
  add(projectId: string, cardId: string, input: AddCardReviewNoteInput): Promise<CardReviewNote>;
  resolve(projectId: string, cardId: string, noteId: string): Promise<void>;
}
