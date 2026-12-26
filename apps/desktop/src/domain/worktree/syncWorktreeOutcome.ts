export type SyncWorktreeOutcome =
  { kind: "synced" } | { kind: "conflicts"; files: string[] } | { kind: "blocked"; reason: string };
