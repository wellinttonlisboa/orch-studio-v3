/** Kanban v2 column / card lifecycle status. */
export type CardStatus = "with_agent" | "with_you" | "waiting" | "staging" | "done";

export const CARD_STATUS_ORDER: readonly CardStatus[] = [
  "with_agent",
  "with_you",
  "waiting",
  "staging",
  "done",
] as const;

/** Maximum concurrent cards in **With Agent**. */
export const WITH_AGENT_WIP_LIMIT = 2;

/** Parses a wire token into a card status (including legacy v1 tokens). */
export function parseCardStatus(raw: string): CardStatus | null {
  switch (raw) {
    case "with_agent":
    case "in_progress":
      return "with_agent";
    case "with_you":
    case "blocked":
      return "with_you";
    case "waiting":
    case "backlog":
      return "waiting";
    case "staging":
      return "staging";
    case "done":
      return "done";
    default:
      return null;
  }
}
