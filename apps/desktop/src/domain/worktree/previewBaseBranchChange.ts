export type PreviewBaseBranchChange = {
  oldBaseBranch: string;
  newBaseBranch: string;
  commitsToReplay: string[];
  potentialConflictWarning: boolean;
};
