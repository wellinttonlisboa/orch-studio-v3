import type { MergeAnswer } from "@/domain/agentSession/copyMerge";

/** What a person can do about a conflict. */
export type MergeActions = {
  cliName: string;
  /** Whether the agent works now, and cannot be asked. */
  working: boolean;
  /** Without an answer it is open again. */
  decide: (id: string, answer: MergeAnswer | null) => void;
  ask: (id: string) => void;
};
