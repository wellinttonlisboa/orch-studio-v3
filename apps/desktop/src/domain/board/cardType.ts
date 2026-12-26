/** Delivery category for orchestration cards. */
export type CardType = "feature" | "bug" | "hotfix" | "chore";

export const CARD_TYPE_ORDER: CardType[] = ["feature", "bug", "hotfix", "chore"];

export function parseCardType(raw: string): CardType | null {
  if (raw === "feature" || raw === "bug" || raw === "hotfix" || raw === "chore") {
    return raw;
  }
  return null;
}
