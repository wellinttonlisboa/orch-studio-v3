import type { CardGitArea } from "@/domain/cardGit/cardGitArea";

/** One changed file of a card worktree. */
export type CardGitFile = {
  path: string;
  area: CardGitArea;
  additions: number;
  deletions: number;
};
