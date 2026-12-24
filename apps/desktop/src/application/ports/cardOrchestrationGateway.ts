import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRunEvent, AgentRunSnapshot } from "@/domain/board/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardReconcile } from "@/domain/board/cardReconcile";

export type StartCardRunInput = {
  providerSlug: string;
  phase?: string;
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
  subscribeRunEvents(
    projectId: string,
    cardId: string,
    runId: string,
    onEvent: (event: AgentRunEvent) => void,
  ): () => void;
}
