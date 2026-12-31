import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunSnapshot, AgentRunSummary } from "@/domain/agentRun/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardChecks, SpecCheck } from "@/domain/board/cardChecks";
import type { CardReconcile } from "@/domain/board/cardReconcile";
import type { CardReviewReport, ReviewVerdict } from "@/domain/board/cardReview";
import type {
  CardRollout,
  RecordCardDeploymentInput,
  UpdateRolloutValidationInput,
} from "@/domain/board/cardRollout";
import type { TaskPrompt } from "@/domain/board/taskPrompt";

export type StartCardRunInput = {
  /** Agent for this run only. */
  profileSlug?: string | null;
  /** CLI for this run only. */
  providerSlug?: string | null;
  stage?: string;
  /** Only looks at what was done, without moving the card. */
  check?: SpecCheck;
  prompt?: string;
  /** In the implementation, one run for each open task, or for the few that go together. */
  eachTask?: boolean;
  /** Model for this run only. */
  modelId?: string | null;
  /** Effort for this run only. */
  reasoningEffort?: string | null;
  /** What the agent may do without asking. */
  permissionCeiling?: string | null;
};

/** Port for card reconcile, gates, artifacts, and live agent runs. */
export interface CardOrchestrationGateway {
  readonly kind: TransportKind;
  reconcileCard(projectId: string, cardId: string): Promise<CardReconcile>;
  readArtifact(
    projectId: string,
    cardId: string,
    relativePath: string,
  ): Promise<{ relativePath: string; content: string }>;
  saveArtifact(
    projectId: string,
    cardId: string,
    relativePath: string,
    content: string,
  ): Promise<void>;
  approveGate(projectId: string, cardId: string, gate: string): Promise<BoardCard>;
  startRun(projectId: string, cardId: string, input: StartCardRunInput): Promise<AgentRunSnapshot>;
  getLiveRun(projectId: string, cardId: string): Promise<AgentRunSnapshot | null>;
  stopRun(projectId: string, cardId: string): Promise<AgentRunSnapshot>;
  /** Runs that ended, newest first. */
  listRuns(projectId: string, cardId: string): Promise<AgentRunSummary[]>;
  getReviewReport(projectId: string, cardId: string): Promise<CardReviewReport>;
  runReviewChecks(projectId: string, cardId: string): Promise<CardReviewReport>;
  /** Without ids, everything that holds the verdict. */
  triggerAutoFix(
    projectId: string,
    cardId: string,
    findingIds: readonly string[],
  ): Promise<AgentRunSnapshot>;
  /** Without a reason the finding comes back. */
  dismissFinding(
    projectId: string,
    cardId: string,
    findingId: string,
    reason: string | null,
  ): Promise<void>;
  getChecks(projectId: string, cardId: string): Promise<CardChecks>;
  tickChecklistItem(
    projectId: string,
    cardId: string,
    itemId: string,
    checked: boolean,
  ): Promise<void>;
  listTaskPrompts(projectId: string, cardId: string): Promise<TaskPrompt[]>;
  saveTaskGuidance(projectId: string, cardId: string, taskId: string, text: string): Promise<void>;
  submitVerdict(
    projectId: string,
    cardId: string,
    verdict: ReviewVerdict,
    notes?: string,
  ): Promise<BoardCard>;
  getRollout(projectId: string, cardId: string): Promise<CardRollout>;
  recordDeployment(
    projectId: string,
    cardId: string,
    input: RecordCardDeploymentInput,
  ): Promise<CardRollout>;
  updateRolloutValidation(
    projectId: string,
    cardId: string,
    input: UpdateRolloutValidationInput,
  ): Promise<CardRollout>;
  promoteToProduction(
    projectId: string,
    cardId: string,
  ): Promise<{ card: BoardCard; rollout: CardRollout }>;
  completeRelease(
    projectId: string,
    cardId: string,
    postmortemSummary?: string,
  ): Promise<{ card: BoardCard; rollout: CardRollout }>;
}
