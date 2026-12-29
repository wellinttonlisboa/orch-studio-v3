import type { CopyMerge, MergeChoice, MergeWork } from "@/domain/agentSession/copyMerge";

/** Port for joining the separate copy of a conversation with a project that changed meanwhile. */
export interface CopyMergeGateway {
  /** Tries it with the files as they are now, and changes nothing. */
  read(sessionId: string): Promise<CopyMerge>;
  /** Without an answer the conflict is open again. */
  choose(sessionId: string, choices: MergeChoice[]): Promise<MergeWork>;
  /** Forgets everything that was decided and proposed. */
  startOver(sessionId: string): Promise<MergeWork>;
  /** Asks the agent of the conversation. Without conflicts, about every one that is open. */
  ask(sessionId: string, conflicts: string[]): Promise<void>;
}
