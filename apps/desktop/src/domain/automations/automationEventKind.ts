export const AUTOMATION_EVENT_KINDS = [
  "card_moved",
  "card_step_transitioned",
  "git_drift_detected",
  "pull_request_opened",
  "ci_failed",
  "verification_gate_failed",
] as const;

export type AutomationEventKind = (typeof AUTOMATION_EVENT_KINDS)[number];

export function isAutomationEventKind(raw: string): raw is AutomationEventKind {
  return (AUTOMATION_EVENT_KINDS as readonly string[]).includes(raw);
}
