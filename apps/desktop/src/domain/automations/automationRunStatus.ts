export const AUTOMATION_RUN_STATUSES = ["succeeded", "failed", "skipped"] as const;

export type AutomationRunStatus = (typeof AUTOMATION_RUN_STATUSES)[number];

export function isAutomationRunStatus(raw: string): raw is AutomationRunStatus {
  return (AUTOMATION_RUN_STATUSES as readonly string[]).includes(raw);
}
