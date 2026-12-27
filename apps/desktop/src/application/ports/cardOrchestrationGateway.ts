import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AgentRequestAnswer,
  AgentRunEvent,
  AgentRunOutput,
  AgentRunSnapshot,
  AgentRunSummary,
} from "@/domain/board/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardReconcile } from "@/domain/board/cardReconcile";
import type { CardReviewReport, ReviewVerdict } from "@/domain/board/cardReview";
import type {
  CardRollout,
  RecordCardDeploymentInput,
  UpdateRolloutValidationInput,
} from "@/domain/board/cardRollout";

export type StartCardRunInput = {
  /** Agent for this run only. */
  profileSlug?: string | null;
  /** CLI for this run only. */
  providerSlug?: string | null;
  stage?: string;
  prompt?: string;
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
  /** Answers the item of a run that waits for a person. */
  answerRequest(
    projectId: string,
    cardId: string,
    runId: string,
    itemId: string,
    answer: AgentRequestAnswer,
  ): Promise<void>;
  /** Runs that ended, newest first. */
  listRuns(projectId: string, cardId: string): Promise<AgentRunSummary[]>;
  /** All that a run that ended did. */
  getRunOutput(projectId: string, cardId: string, runId: string): Promise<AgentRunOutput>;
  /** Follows a run that is happening. The first event brings everything until then. */
  subscribeRunEvents(
    projectId: string,
    cardId: string,
    runId: string,
    onEvent: (event: AgentRunEvent) => void,
  ): () => void;
  getReviewReport(projectId: string, cardId: string): Promise<CardReviewReport>;
  runReviewChecks(projectId: string, cardId: string): Promise<CardReviewReport>;
  triggerAutoFix(projectId: string, cardId: string): Promise<AgentRunSnapshot>;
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
