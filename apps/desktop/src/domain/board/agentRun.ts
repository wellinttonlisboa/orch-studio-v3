/** Live agent CLI run snapshot. */
export interface AgentRunSnapshot {
  id: string;
  cardId: string;
  stage: string;
  providerSlug: string;
  status: string;
  inputTokens: number;
  outputTokens: number;
  estimatedCostUsd: number;
  currentTask: string;
  startedAtUnixMs: number;
}

/** Streaming agent run events (HTTP SSE / mocked in tests). */
export type AgentRunEvent =
  | { kind: "status_changed"; status: string }
  | { kind: "tool_use"; toolName: string }
  | { kind: "output_chunk"; stream: string; text: string }
  | {
      kind: "metrics_updated";
      inputTokens: number;
      outputTokens: number;
      estimatedCostUsd: number;
      currentTask: string;
    }
  | { kind: "completed" }
  | { kind: "failed"; code: string; subject: string }
  | { kind: "stopped" };
