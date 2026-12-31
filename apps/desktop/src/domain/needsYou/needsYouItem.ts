import type { NeedsYouGroup } from "@/domain/needsYou/needsYouGroup";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

type NeedsYouItemBase = {
  id: string;
  group: NeedsYouGroup;
};

/** A health check that did not pass. */
export type NeedsYouHealthItem = NeedsYouItemBase & {
  group: "health";
  checkId: string;
};

/** A card that waits for a person on the board. */
export type NeedsYouBoardItem = NeedsYouItemBase & {
  group: "board";
  cardId: string;
  cardTitle: string;
  reason: "pending_approval" | "open_question" | "unresolved_clarification";
};

/** A blocking question from a conversation. */
export type NeedsYouConversationItem = NeedsYouItemBase & {
  group: "conversations";
  cardId: string;
  cardTitle: string;
  questionId: string;
  prompt: string;
};

/** An attention item that is not already a board approval or a blocking question. */
export type NeedsYouAttentionItem = NeedsYouItemBase & {
  group: "attention";
  item: AttentionItem;
};

/** A permission the agent asked a person to grant. */
export type NeedsYouPermissionItem = NeedsYouItemBase & {
  group: "permissions";
  approvalId: string;
  target: string;
};

/** A card worktree that waits for Keep or Remove. */
export type NeedsYouWorktreeItem = NeedsYouItemBase & {
  group: "worktree";
  cardId: string;
  cardTitle: string;
  path: string;
  dirty: boolean;
};

/** One thing that waits for the person. */
export type NeedsYouItem =
  | NeedsYouHealthItem
  | NeedsYouBoardItem
  | NeedsYouConversationItem
  | NeedsYouAttentionItem
  | NeedsYouPermissionItem
  | NeedsYouWorktreeItem;
