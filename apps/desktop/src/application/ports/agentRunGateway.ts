import type { TransportKind } from "@/application/ports/systemGateway";
import type { AgentRequestAnswer, AgentRunEvent, AgentRunOutput } from "@/domain/agentRun/agentRun";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";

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
  /** Agents that work now, in every project, oldest first. */
  listWorkingAgents(): Promise<WorkingAgent[]>;
  /** Told when the agents at work change. */
  subscribeActivity?(onAgents: (agents: WorkingAgent[]) => void): () => void;
  /** Told when a run, the queue, or what waits for a person changes. */
  subscribeActivityChanges?(onChange: (kind: string) => void): () => void;
  /** Stops a run of a card or of a conversation. */
  stopRun?(projectId: string, runId: string): Promise<void>;
  /** Runs whose plan the person waits for. */
  listPlanReminders(projectId: string): Promise<string[]>;
  /** Asks to be told when the plan that stopped a run is back, or not anymore. */
  changePlanReminder(projectId: string, runId: string, wanted: boolean): Promise<void>;
  /** Answers the item of a run that waits for a person. */
  answerRequest(
    projectId: string,
    runId: string,
    itemId: string,
    answer: AgentRequestAnswer,
  ): Promise<void>;
}
