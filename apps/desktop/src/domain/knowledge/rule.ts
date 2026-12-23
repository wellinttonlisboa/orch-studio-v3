import type { RuleScope } from "@/domain/knowledge/ruleScope";
import type { RuleSeverity } from "@/domain/knowledge/ruleSeverity";

/** Lint-style project rule. */
export interface ProjectRule {
  id: string;
  name: string;
  description: string;
  severity: RuleSeverity;
  scope: RuleScope;
  pattern: string;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}
