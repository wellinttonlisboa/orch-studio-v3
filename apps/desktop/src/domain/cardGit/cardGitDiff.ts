/** Diff of one file in a card worktree. */
export type CardGitDiff = {
  path: string;
  patch: string;
  oldContents: string;
  newContents: string;
};
