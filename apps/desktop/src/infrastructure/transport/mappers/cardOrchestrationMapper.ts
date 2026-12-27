import type { AgentRunEvent, AgentRunSnapshot } from "@/domain/board/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardReconcile } from "@/domain/board/cardReconcile";
import type {
  AgentRunEventDto,
  AgentRunSnapshotDto,
  CardDto,
  CardReconcileDto,
} from "@/infrastructure/generated/bindings";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";
import { mapNextCardActivity } from "@/infrastructure/transport/mappers/mapNextCardActivity";

export function mapCardReconcile(dto: CardReconcileDto): CardReconcile {
  return {
    stage: dto.stage,
    activeStages: dto.active_stages,
    skippedStages: dto.skipped_stages,
    hasSpec: dto.has_spec,
    hasPlan: dto.has_plan,
    hasTasks: dto.has_tasks,
    hasPrompts: dto.has_prompts,
    pendingGate: dto.pending_gate ?? null,
    nextActivity: mapNextCardActivity(dto.next_activity),
  };
}

export function mapAgentRunSnapshot(dto: AgentRunSnapshotDto): AgentRunSnapshot {
  return {
    id: dto.id,
    cardId: dto.card_id,
    stage: dto.stage,
    providerSlug: dto.provider_slug,
    status: dto.status,
    inputTokens: dto.input_tokens,
    outputTokens: dto.output_tokens,
    estimatedCostUsd: dto.estimated_cost_usd ?? 0,
    currentTask: dto.current_task,
    startedAtUnixMs: dto.started_at_unix_ms,
  };
}

export function mapAgentRunEvent(dto: AgentRunEventDto): AgentRunEvent {
  switch (dto.kind) {
    case "status_changed":
      return { kind: "status_changed", status: dto.status };
    case "tool_use":
      return { kind: "tool_use", toolName: dto.tool_name };
    case "output_chunk":
      return { kind: "output_chunk", stream: dto.stream, text: dto.text };
    case "metrics_updated":
      return {
        kind: "metrics_updated",
        inputTokens: dto.input_tokens,
        outputTokens: dto.output_tokens,
        estimatedCostUsd: dto.estimated_cost_usd ?? 0,
        currentTask: dto.current_task,
      };
    case "completed":
      return { kind: "completed" };
    case "failed":
      return { kind: "failed", code: dto.code, subject: dto.subject };
    case "stopped":
      return { kind: "stopped" };
    default: {
      const _exhaustive: never = dto;
      return _exhaustive;
    }
  }
}

export function mapApprovedCard(dto: CardDto): BoardCard {
  return mapBoardCard(dto);
}
