import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRequestAnswer, AgentRunEvent, AgentRunOutput } from "@/domain/agentRun/agentRun";

/** Port for a run of an agent, whatever it works for. */
export interface AgentRunGateway {
  readonly kind: TransportKind;
  /** All that a run that ended did. */
  getRunOutput(projectId: string, runId: string): Promise<AgentRunOutput>;
  /** Follows a run that is happening. The first event brings everything until then. */
  subscribeRunEvents(
    projectId: string,
    runId: string,
    onEvent: (event: AgentRunEvent) => void,
  ): () => void;
  /** Answers the item of a run that waits for a person. */
  answerRequest(
    projectId: string,
    runId: string,
    itemId: string,
    answer: AgentRequestAnswer,
  ): Promise<void>;
}
