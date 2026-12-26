/** Why a card projects into the **Needs you** column. */
export type NeedsYouReason =
  | "pending_approval"
  | "unresolved_clarification"
  | "stalled_session"
  | "human_gate"
  | "status_with_you";

export function parseNeedsYouReason(raw: string): NeedsYouReason | null {
  switch (raw) {
    case "pending_approval":
    case "unresolved_clarification":
    case "stalled_session":
    case "human_gate":
    case "status_with_you":
      return raw;
    default:
      return null;
  }
}
