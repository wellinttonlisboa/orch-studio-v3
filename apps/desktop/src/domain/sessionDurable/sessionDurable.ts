import type { AgentSessionMessage } from "@/domain/agentSession/agentSession";

export type SessionHealthState = "healthy" | "quiet" | "stalled" | "stopping";

export type SessionHealth = {
  health: SessionHealthState;
};

export type SessionInputMode = "steer" | "queue";

export type SessionBehavior = {
  quietAfterSecs: number;
  stopGraceSecs: number;
  inputMode: SessionInputMode;
};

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
