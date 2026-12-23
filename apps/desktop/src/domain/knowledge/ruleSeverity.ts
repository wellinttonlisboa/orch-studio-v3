/** Rule enforcement level. */
export type RuleSeverity = "info" | "warning" | "error";

export const ruleSeverities: RuleSeverity[] = ["info", "warning", "error"];

export function parseRuleSeverity(raw: string): RuleSeverity | null {
  if ((ruleSeverities as string[]).includes(raw)) {
    return raw as RuleSeverity;
  }
  return null;
}
