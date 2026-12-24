/** Rollout deployment for homolog or production. */
export type RolloutDeployment = {
  environment: "homolog" | "production";
  version: string;
  featureFlag: string;
  rolloutPercentage: number;
  pipelineUrl: string | null;
  status: "pending" | "deployed" | "verified" | "rolled_back";
  deployedAt: string | null;
  notes: string;
};

/** Homolog validation checklist row. */
export type RolloutValidationItem = {
  id: string;
  kind: "criterion" | "regression";
  code: string;
  label: string;
  status: "pending" | "passed" | "failed";
  evidenceNote: string;
};

/** Rollout aggregate for the card journey UI. */
export type CardRollout = {
  cardId: string;
  homolog: RolloutDeployment | null;
  production: RolloutDeployment | null;
  validations: RolloutValidationItem[];
  releaseNotesGenerated: boolean;
  postmortemGenerated: boolean;
  hasReleaseMarkdown: boolean;
  hasPostmortemMarkdown: boolean;
  requiresPostmortem: boolean;
};

export type RecordCardDeploymentInput = {
  environment: "homolog" | "production";
  version: string;
  featureFlag: string;
  rolloutPercentage: number;
  pipelineUrl?: string;
  status: RolloutDeployment["status"];
  notes: string;
};

export type UpdateRolloutValidationInput = {
  validationId: string;
  status: RolloutValidationItem["status"];
  evidenceNote: string;
};
