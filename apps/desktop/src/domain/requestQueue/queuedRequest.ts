/** What a request asks the agent to do. */
export type RequestWorkType = "card" | "chat" | "quick_task";

/** A request that waits for a plan. */
export interface QueuedRequest {
  id: string;
  projectId: string;
  workType: RequestWorkType;
  providerSlug: string;
  prompt: string;
  queuedAtUnixMs: number;
  position: number;
}

/** What a dispatch answers. */
export interface DispatchResult {
  status: "queued" | "started";
  queued: QueuedRequest | null;
  cardId: string | null;
  sessionId: string | null;
}
