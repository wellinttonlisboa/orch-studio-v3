/** Spec-kit artifact listing entry. */
export type SpecArtifactEntry = {
  relativePath: string;
  sizeBytes: number;
};

/** Artifact body loaded or saved via spec-kit store. */
export type SpecArtifactBody = {
  relativePath: string;
  content: string;
};

/** Analyze gate finding severity. */
export type SpecAnalyzeSeverity = "error" | "warning";

export type SpecAnalyzeFinding = {
  severity: SpecAnalyzeSeverity;
  code: string;
  message: string;
};

/** Constitution / analyze gate report. */
export type SpecAnalyzeReport = {
  passed: boolean;
  findings: SpecAnalyzeFinding[];
  unresolvedClarifications: number;
};

export type TasksMdSummary = {
  total: number;
  completed: number;
};

export type ToggleSpecTaskResult = {
  content: string;
  summary: TasksMdSummary;
};
