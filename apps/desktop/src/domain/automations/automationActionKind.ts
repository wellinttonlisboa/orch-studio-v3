export const AUTOMATION_ACTION_KINDS = [
  "run_doctor",
  "run_verification_gate",
  "run_command",
  "create_sprint_digest",
  "notify_needs_you",
] as const;

export type AutomationActionKind = (typeof AUTOMATION_ACTION_KINDS)[number];

export function isAutomationActionKind(raw: string): raw is AutomationActionKind {
  return (AUTOMATION_ACTION_KINDS as readonly string[]).includes(raw);
}
