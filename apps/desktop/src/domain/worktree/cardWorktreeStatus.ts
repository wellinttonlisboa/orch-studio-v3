/** Live status of a card worktree for the board chips. */
export type CardWorktreeStatus = {
  cardId: string;
  humanId: string;
  branch: string | null;
  path: string | null;
  exists: boolean;
  dirty: boolean;
  additions: number;
  deletions: number;
};
