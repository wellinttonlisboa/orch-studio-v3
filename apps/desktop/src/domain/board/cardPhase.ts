/** Ordered orchestration pipeline phase. */
export type CardPhase =
  | "specify"
  | "analysis"
  | "test_design"
  | "tasks"
  | "prompts"
  | "implement"
  | "review"
  | "verdict"
  | "homolog"
  | "production";

export const CARD_PHASE_ORDER: CardPhase[] = [
  "specify",
  "analysis",
  "test_design",
  "tasks",
  "prompts",
  "implement",
  "review",
  "verdict",
  "homolog",
  "production",
];

export function parseCardPhase(raw: string): CardPhase | null {
  return CARD_PHASE_ORDER.includes(raw as CardPhase) ? (raw as CardPhase) : null;
}
