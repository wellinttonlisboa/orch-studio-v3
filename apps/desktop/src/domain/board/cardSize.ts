/** Scope controlling which pipeline phases are active. */
export type CardSize = "small" | "medium" | "large";

export const CARD_SIZE_ORDER: CardSize[] = ["small", "medium", "large"];

export function parseCardSize(raw: string): CardSize | null {
  if (raw === "small" || raw === "medium" || raw === "large") {
    return raw;
  }
  return null;
}
