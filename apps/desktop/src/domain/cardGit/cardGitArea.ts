/** Where a changed file sits in a card worktree. */
export type CardGitArea = "staged" | "unstaged" | "untracked";

/** Parses a transport area token. */
export function parseCardGitArea(raw: string): CardGitArea {
  if (raw === "staged" || raw === "unstaged" || raw === "untracked") {
    return raw;
  }
  return "unstaged";
}
