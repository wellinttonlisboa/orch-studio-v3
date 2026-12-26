export type WorktreeDriftStatus = {
  behindCount: number;
  aheadCount: number;
  baseBranch: string;
  baseSha: string;
  latestBaseSha: string;
  dirtyFiles: string[];
  hasConflicts: boolean;
  offlineFallback: boolean;
};
