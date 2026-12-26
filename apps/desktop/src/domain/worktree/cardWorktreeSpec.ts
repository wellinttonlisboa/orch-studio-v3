export type CardWorktreeSpec = {
  cardId: string;
  baseRemote: string;
  baseBranch: string;
  baseSha: string;
  branchName: string;
  worktreePath: string;
  materialized: boolean;
  baseFromPolicy: boolean;
  overrideReason?: string | null;
};
