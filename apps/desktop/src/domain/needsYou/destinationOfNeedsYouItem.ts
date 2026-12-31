import type { NeedsYouDestination } from "@/domain/needsYou/needsYouDestination";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";

/** Where one waiting item is solved. */
export function destinationOfNeedsYouItem(item: NeedsYouItem): NeedsYouDestination {
  switch (item.group) {
    case "health":
      return { type: "healthCheck", checkId: item.checkId };
    case "board":
      if (item.reason === "pending_approval") {
        return { type: "boardCard", cardId: item.cardId, tab: "refine" };
      }
      if (item.reason === "open_question") {
        return { type: "boardCard", cardId: item.cardId, tab: "live" };
      }
      return { type: "boardCard", cardId: item.cardId };
    case "conversations":
      return { type: "boardCard", cardId: item.cardId, tab: "live" };
    case "attention":
      return { type: "attention", item: item.item };
    case "permissions":
      return { type: "approvalsBanner" };
    case "worktree":
      return { type: "boardCard", cardId: item.cardId };
  }
}
