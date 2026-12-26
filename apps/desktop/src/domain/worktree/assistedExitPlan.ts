export type AssistedExitBlocker = {
  kind: string;
  detail?: string;
};

export type AssistedExitPlan = {
  ready: boolean;
  targetBaseBranch: string;
  featureBranch: string;
  prUrl?: string;
  ghCommandPreview?: string;
  blockers: AssistedExitBlocker[];
  cleanWorkingTree: boolean;
  driftBehind: number;
};
