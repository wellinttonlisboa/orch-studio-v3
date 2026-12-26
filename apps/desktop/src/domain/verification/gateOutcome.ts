/** Terminal verification gate outcome token (API-aligned). */
export type GateOutcome =
  "passed" | "cap_reached" | "no_progress" | "blocked" | "failed" | "timed_out";

const GATE_OUTCOMES: readonly GateOutcome[] = [
  "passed",
  "cap_reached",
  "no_progress",
  "blocked",
  "failed",
  "timed_out",
] as const;

export function parseGateOutcome(raw: string): GateOutcome | null {
  if ((GATE_OUTCOMES as readonly string[]).includes(raw)) {
    return raw as GateOutcome;
  }
  return null;
}
