/** How a path appears in git status. */
export type GitFileChangeKind = "untracked" | "modified" | "staged" | "staged_modified" | "deleted";

/** One changed path in a status snapshot. */
export interface GitChangedFile {
  path: string;
  kind: GitFileChangeKind;
}

/** Git working tree snapshot for a project. */
export interface GitStatus {
  branch: string | null;
  isClean: boolean;
  ahead: number;
  behind: number;
  files: GitChangedFile[];
}

/** True when the path is represented in the index (staged). */
export function isGitPathStaged(kind: GitFileChangeKind): boolean {
  return kind === "staged" || kind === "staged_modified";
}
