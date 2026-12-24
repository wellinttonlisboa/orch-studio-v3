/** Delivery category for orchestration cards. */
export type CardType = "feature" | "bug" | "hotfix";

export const CARD_TYPE_ORDER: CardType[] = ["feature", "bug", "hotfix"];

export function parseCardType(raw: string): CardType | null {
  if (raw === "feature" || raw === "bug" || raw === "hotfix") {
    return raw;
  }
  return null;
}
