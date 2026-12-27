/** What a card waits a person for. */
const NEEDS_YOU_REASONS = [
  "agent_request",
  "pending_approval",
  "open_question",
  "unresolved_clarification",
  "failed_run",
  "human_gate",
] as const;

export type NeedsYouReason = (typeof NEEDS_YOU_REASONS)[number];

export function parseNeedsYouReason(raw: string): NeedsYouReason | null {
  return NEEDS_YOU_REASONS.find((reason) => reason === raw) ?? null;
}
