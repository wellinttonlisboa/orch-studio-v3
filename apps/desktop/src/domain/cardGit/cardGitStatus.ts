import type { CardGitCommit } from "@/domain/cardGit/cardGitCommit";
import type { CardGitFile } from "@/domain/cardGit/cardGitFile";
import type { CardGitPullRequest } from "@/domain/cardGit/cardGitPullRequest";

/** Git snapshot of a card worktree. */
export type CardGitStatus = {
  cardId: string;
  humanId: string;
  branch: string;
  base: string;
  path: string;
  ahead: number;
  behind: number;
  additions: number;
  deletions: number;
  files: CardGitFile[];
  commits: CardGitCommit[];
  pullRequest: CardGitPullRequest | null;
};

/** Files of one area. */
export function cardGitFilesIn(status: CardGitStatus, area: CardGitFile["area"]): CardGitFile[] {
  return status.files.filter((file) => file.area === area);
}
