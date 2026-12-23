/** Per-agent economics roll-up. */
export interface AgentKindBreakdown {
  agentKindSlug: string;
  runCount: number;
  totalTokens: number;
  totalCostUsd: number;
  gatePassCount: number;
}

/** Project-level quality and cost summary. */
export interface ProjectQualitySummary {
  totalRuns: number;
  totalTokens: number;
  totalCostUsd: number;
  gatePassRate: number;
  byAgentKind: AgentKindBreakdown[];
}

/** Card-scoped quality summary. */
export interface CardQualitySummary {
  cardId: string;
  totalRuns: number;
  totalTokens: number;
  totalCostUsd: number;
  gatePassRate: number;
  byAgentKind: AgentKindBreakdown[];
}

/** One session economics row. */
export interface SessionMetric {
  id: string;
  cardId?: string;
  agentKindSlug: string;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  costUsd: number;
  gateVerdict: "pass" | "warn" | "block";
  durationMs: number;
  recordedAtUnixMs: number;
}
