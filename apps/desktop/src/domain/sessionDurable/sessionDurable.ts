import type { AgentSessionMessage } from "@/domain/agentSession/agentSession";

export type SessionCheckpoint = {
  id: string;
  sessionId: string;
  turnIndex: number;
  label: string;
  gitTreeSha: string | null;
  changedFiles: string[];
  createdAtUnixMs: number;
};

export type RewindFileChange = {
  path: string;
  changeKind: string;
};

export type RewindPreview = {
  messagesToRemove: AgentSessionMessage[];
  fileChanges: RewindFileChange[];
};

export type RewindMode = "conversation_only" | "conversation_and_files";

export type SideChatMessage = {
  role: string;
  content: string;
  createdAtUnixMs: number;
};
