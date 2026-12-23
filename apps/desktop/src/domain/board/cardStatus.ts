/** Kanban column / card lifecycle status. */
export type CardStatus = "backlog" | "in_progress" | "blocked" | "done";

export const CARD_STATUS_ORDER: readonly CardStatus[] = [
  "backlog",
  "in_progress",
  "blocked",
  "done",
] as const;

/** Parses a wire token into a card status. */
export function parseCardStatus(raw: string): CardStatus | null {
  if (raw === "backlog" || raw === "in_progress" || raw === "blocked" || raw === "done") {
    return raw;
  }
  return null;
}
