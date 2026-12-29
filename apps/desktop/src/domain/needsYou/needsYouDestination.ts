import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** Where Needs you takes the person, or that the sources are not ready. */
export type NeedsYouDestination =
  | { type: "loading" }
  | { type: "none" }
  | { type: "healthProblems" }
  | { type: "healthCheck"; checkId: string }
  | { type: "boardCard"; cardId: string; tab?: "refine" | "live" }
  | { type: "boardFocusYou" }
  | { type: "attention"; item: AttentionItem }
  | { type: "approvalsBanner" }
  | { type: "choose" };
