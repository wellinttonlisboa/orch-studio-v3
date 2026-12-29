/** How much care a card asks for: how long its documents are and what a person approves. */
export type CardSize = "small" | "medium" | "large";

export const CARD_SIZE_ORDER: CardSize[] = ["small", "medium", "large"];

export function parseCardSize(raw: string): CardSize | null {
  if (raw === "small" || raw === "medium" || raw === "large") {
    return raw;
  }
  return null;
}
