/** Steering file write outcome. */
export type SyncedRuleAction = "written" | "unchanged";

export type SyncedRuleFile = {
  relativePath: string;
  action: SyncedRuleAction;
};

export type AgentRuleSyncEntry = {
  kind: string;
  written: SyncedRuleFile[];
  unchanged: SyncedRuleFile[];
  errors: string[];
};

export type RuleSyncReport = {
  projectId: string;
  entries: AgentRuleSyncEntry[];
};
