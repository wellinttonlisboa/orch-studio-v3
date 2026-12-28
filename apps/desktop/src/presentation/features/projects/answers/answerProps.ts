import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** Something of a card that waits for the person. */
export type AnswerProps = {
  item: AttentionItem;
  projectId: string;
  cardId: string;
  /** The question, the approval, the gate, or the run. */
  subjectId: string;
};
