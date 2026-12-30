import type { NewAttachment } from "@/domain/agentSession/attachment";

/** What a request asks the agent to do. */
export type RequestWorkType = "card" | "chat" | "quick_task" | "initiative";

/** Whether a request still waits, or stayed after it could not start. */
export type RequestQueueStatus = "waiting" | "failed";

/** What the agent may do without asking. */
export type RequestPermission = "read_only" | "approval_required" | "workspace_write";

/** A request that waits for a plan. */
export interface QueuedRequest {
  id: string;
  projectId: string;
  workType: RequestWorkType;
  providerSlug: string;
  prompt: string;
  modelId: string | null;
  reasoningEffort: string | null;
  permissionCeiling: RequestPermission;
  attachments: NewAttachment[];
  status: RequestQueueStatus;
  failureCode: string | null;
  failureSubject: string | null;
  queuedAtUnixMs: number;
  position: number;
}

/** What a dispatch answers. */
export interface DispatchResult {
  status: "queued" | "started";
  queued: QueuedRequest | null;
  cardId: string | null;
  sessionId: string | null;
  runId: string | null;
}

/** Whether a request can start. */
export interface RequestPreflight {
  ready: boolean;
  code: string | null;
}

/** What a person picked besides the words. */
export interface DispatchChoice {
  modelId: string | null;
  reasoningEffort: string | null;
  permissionCeiling: RequestPermission;
  attachments: NewAttachment[];
}
