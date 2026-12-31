import type { BoardColumn } from "@/domain/board/boardColumn";
import type { BoardCard } from "@/domain/board/card";

/** A card may move only when a domain transition can change its column. */
export function canDropBoardCard(card: BoardCard, target: BoardColumn): boolean {
  const from = card.boardColumn ?? "waiting";
  if (from === target) {
    return false;
  }
  if (from === "waiting" && target === "working") {
    return card.stage === "implement" || card.stage === "tasks";
  }
  if (from === "needs_you" && target === "working") {
    return card.needsYouReason === "human_gate" || card.needsYouReason === "failed_run";
  }
  return false;
}
