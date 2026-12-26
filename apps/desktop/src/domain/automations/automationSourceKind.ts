export const AUTOMATION_SOURCE_KINDS = ["trigger", "routine"] as const;

export type AutomationSourceKind = (typeof AUTOMATION_SOURCE_KINDS)[number];

export function isAutomationSourceKind(raw: string): raw is AutomationSourceKind {
  return (AUTOMATION_SOURCE_KINDS as readonly string[]).includes(raw);
}
