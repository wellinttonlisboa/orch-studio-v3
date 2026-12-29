import type { CardWorkStage } from "@/domain/board/cardStage";

/** Hub pill label tokens from the API. */
export type ProjectHubLabel = "not_initialized" | "initialized" | "initialized_spec_kit";

/** Doctor rollup level on a hub card. */
export type ProjectHubDoctorLevel = "ok" | "warning" | "error";

export interface ProjectHubGit {
  hasGit: boolean;
  currentBranch?: string;
  dirtyChangeCount: number;
  worktreeCount: number;
  isClean: boolean;
  baseBranch?: string;
  defaultRemote?: string;
  localBranches: string[];
  remoteBranches: string[];
}

export interface ProjectHubDoctor {
  level: ProjectHubDoctorLevel;
  passCount: number;
  warnCount: number;
  failCount: number;
  totalCount: number;
  /** Id of the first of the worst checks. Null when all passed. */
  worst: string | null;
}

export interface ProjectHubCounts {
  activeCards: number;
  vaultSecretCount: number;
  activeAgentSessions: number;
}

export interface ProjectHubLayout {
  initialized: boolean;
  specKitDetected: boolean;
  hubLabel: ProjectHubLabel;
  hasConstitution: boolean;
  constitutionSource?: "project" | "spec_kit";
}

/** Cards of a stage. */
export interface StageCards {
  stage: CardWorkStage;
  count: number;
}

/** Enriched project row for the Projects Hub. */
export interface ProjectHubEntry {
  id: string;
  displayName: string;
  path: string;
  shortPath: string;
  favorite: boolean;
  lastOpenedAt?: string;
  lastActivityLabel?: string;
  healthStatus: string;
  needsAttention: boolean;
  git: ProjectHubGit;
  layout: ProjectHubLayout;
  doctor: ProjectHubDoctor;
  counts: ProjectHubCounts;
  /** Names of what it is written with. */
  stacks: string[];
  /** Cards of each stage that has any, in order. The delivered ones are not here. */
  cardsByStage: StageCards[];
}
