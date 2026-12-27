import type { ContextReading, ContextWindow } from "@/domain/agentRun/contextWindow";
import type { SessionTurn } from "@/domain/agentSession/agentSession";

/** What a conversation takes of the memory of its agent, and what can be done about it. */
export type ConversationContext = {
  now: ContextWindow;
  /** Runs of the same CLI, the oldest first. */
  runs: ContextReading[];
  turns: SessionTurn[];
  cliName: string;
  /** Null when the CLI does not know how to. */
  sumUp: (() => void) | null;
  /** Opens the way to another conversation. */
  handOff: () => void;
  /** Whether they can be asked for now. */
  ready: boolean;
};
