import type { CardStage } from "@/domain/board/cardStage";

export type MergeRequestState = "open" | "merged" | "closed";
export type PipelineState = "passed" | "failed" | "running" | "stopped";

export interface MergeRequestSummary {
  number: number;
  title: string;
  /** Whether it is not ready yet. */
  draft: boolean;
  state: MergeRequestState;
  sourceBranch: string;
  targetBranch: string;
  author: string | null;
  /** Null without a pipeline. */
  pipeline: PipelineState | null;
  approvals: {
    given: number;
    /** Null on a server that does not ask for them. */
    left: number | null;
  };
  /** Conversations that wait for an end. */
  openThreads: number;
  /** Whether it fights with the other branch. */
  conflicts: boolean;
  updatedAtUnixMs: number;
  /** Its page on the site. */
  page: string;
  /** The card whose branch it brings. */
  card: { id: string; title: string; stage: CardStage } | null;
}

export interface MergeRequest extends MergeRequestSummary {
  description: string;
  pipelineFinishedAtUnixMs: number | null;
  /** Names of the jobs that stopped the pipeline. */
  failedJobs: string[];
  reviewers: { name: string; username: string; approved: boolean; reviewed: boolean }[];
  added: number;
  removed: number;
}

export interface MergeRequestPage {
  mergeRequests: MergeRequestSummary[];
  /** Where the next page begins. Null on the last one. */
  next: string | null;
  counts: { open: number; mine: number; toReview: number };
}

/** What would go in the merge request of a card. */
export interface MergeRequestPlan {
  sourceBranch: string;
  targetBranch: string;
  /** Null when the branch does not exist yet. */
  commits: number | null;
  /** Of these, the ones that were never sent. */
  commitsToSend: number;
  /** Files with changes that are in no commit, and stay behind. */
  uncommittedFiles: number;
}

export interface NewMergeRequest {
  title: string;
  description: string;
  targetBranch: string;
  draft: boolean;
}

/** What the agent of the card is asked to solve. */
export type AgentRequest =
  /** Conversations, by id. None of them for all that wait. */
  { about: "threads"; ids: string[] } | { about: "pipeline" };
