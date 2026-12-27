/** A file with changes that are in no commit. */
export interface OutgoingFile {
  /** From the top of the repository. */
  path: string;
  kind: "added" | "modified" | "deleted";
  added: number;
  removed: number;
  /** Whether the name says that a credential may be inside. */
  mayHaveSecret: boolean;
}

/** What a card has that the server does not. */
export interface CardChanges {
  sourceBranch: string;
  targetBranch: string;
  /** Null when the branch does not exist yet. */
  commits: number | null;
  /** The ones that were never sent. */
  commitsToSend: number;
  /** The ones that the same branch has on the server and not here. */
  commitsToBring: number;
  files: OutgoingFile[];
}

export interface AskedCommit {
  files: string[];
  message: string;
}

/** Makes a commit, sends the branch, or both. */
export interface CardChangesToSend {
  commit: AskedCommit | null;
  send: boolean;
}

/** What most needs the person in the branch of a card that already has a merge request. */
export type OutgoingWork =
  { kind: "bring" } | { kind: "files"; count: number } | { kind: "commits"; count: number };

/** Null when the server has everything. What may have a credential is not something to send. */
export function outgoingWork(own: CardChanges): OutgoingWork | null {
  const files = own.files.filter((file) => !file.mayHaveSecret).length;
  if (own.commitsToBring > 0) {
    return { kind: "bring" };
  }
  if (files > 0) {
    return { kind: "files", count: files };
  }
  return own.commitsToSend > 0 ? { kind: "commits", count: own.commitsToSend } : null;
}
