/** Where a waiting item is solved. */
export const NEEDS_YOU_GROUPS = [
  "health",
  "board",
  "conversations",
  "attention",
  "permissions",
  "worktree",
] as const;

export type NeedsYouGroup = (typeof NEEDS_YOU_GROUPS)[number];
