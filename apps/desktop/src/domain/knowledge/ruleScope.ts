/** Where a project rule applies. */
export type RuleScope = "project" | "workspace" | "global";

export const ruleScopes: RuleScope[] = ["project", "workspace", "global"];

export function parseRuleScope(raw: string): RuleScope | null {
  if ((ruleScopes as string[]).includes(raw)) {
    return raw as RuleScope;
  }
  return null;
}
