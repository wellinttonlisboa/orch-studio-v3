import type { AgentRunSnapshot } from "@/domain/agentRun/agentRun";

/** An agent at work, in any project. */
export interface WorkingAgent {
  run: AgentRunSnapshot;
  /** Null when it works for a card. */
  conversationId: string | null;
  projectId: string;
  projectName: string;
  /** Name of the card or of the conversation. */
  title: string;
  /** Whether it may change the files in the folder of the project itself. */
  inProjectFolder: boolean;
  /** What it is doing now, as a stable code, when the last item tells it. */
  doing: string | null;
}
