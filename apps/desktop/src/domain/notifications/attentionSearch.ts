import type { AttentionItem } from "@/domain/notifications/attentionItem";

/** Where a card attention item opens. Agent requests open the Chat IDE approval. */
export function attentionSearch(item: AttentionItem): {
  tab?: string;
  view?: "chat";
  focus?: "approval";
} {
  if (item.kind === "agent_request" && item.cardId) {
    return { view: "chat", focus: "approval" };
  }
  return item.targetTab ? { tab: item.targetTab } : {};
}
