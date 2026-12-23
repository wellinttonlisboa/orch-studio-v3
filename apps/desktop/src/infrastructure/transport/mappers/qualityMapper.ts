import type {
  AgentKindBreakdown,
  CardQualitySummary,
  ProjectQualitySummary,
  SessionMetric,
} from "@/domain/quality/qualitySummary";
import type {
  AgentKindBreakdownDto,
  CardQualitySummaryDto,
  ProjectQualitySummaryDto,
  SessionMetricDto,
} from "@/infrastructure/generated/bindings";

const n = (value: number | null | undefined): number => value ?? 0;

function mapBreakdown(dto: AgentKindBreakdownDto): AgentKindBreakdown {
  return {
    agentKindSlug: dto.agent_kind_slug,
    runCount: n(dto.run_count),
    totalTokens: n(dto.total_tokens),
    totalCostUsd: n(dto.total_cost_usd),
    gatePassCount: n(dto.gate_pass_count),
  };
}

export function mapProjectQualitySummary(dto: ProjectQualitySummaryDto): ProjectQualitySummary {
  return {
    totalRuns: n(dto.total_runs),
    totalTokens: n(dto.total_tokens),
    totalCostUsd: n(dto.total_cost_usd),
    gatePassRate: n(dto.gate_pass_rate),
    byAgentKind: dto.by_agent_kind.map(mapBreakdown),
  };
}

export function mapCardQualitySummary(dto: CardQualitySummaryDto): CardQualitySummary {
  return {
    cardId: dto.card_id,
    totalRuns: n(dto.total_runs),
    totalTokens: n(dto.total_tokens),
    totalCostUsd: n(dto.total_cost_usd),
    gatePassRate: n(dto.gate_pass_rate),
    byAgentKind: dto.by_agent_kind.map(mapBreakdown),
  };
}

export function mapSessionMetric(dto: SessionMetricDto): SessionMetric {
  return {
    id: dto.id,
    cardId: dto.card_id ?? undefined,
    agentKindSlug: dto.agent_kind_slug,
    inputTokens: n(dto.input_tokens),
    outputTokens: n(dto.output_tokens),
    cacheReadTokens: n(dto.cache_read_tokens),
    costUsd: n(dto.cost_usd),
    gateVerdict: dto.gate_verdict as SessionMetric["gateVerdict"],
    durationMs: n(dto.duration_ms),
    recordedAtUnixMs: n(dto.recorded_at_unix_ms),
  };
}
