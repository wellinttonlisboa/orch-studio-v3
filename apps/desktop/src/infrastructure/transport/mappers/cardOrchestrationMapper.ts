import type { AgentRunEvent, AgentRunSnapshot } from "@/domain/board/agentRun";
import type { BoardCard } from "@/domain/board/card";
import type { CardReconcile, NextCardActivity } from "@/domain/board/cardReconcile";
import type {
  AgentRunEventDto,
  AgentRunSnapshotDto,
  CardDto,
  CardReconcileDto,
} from "@/infrastructure/generated/bindings";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";

function mapNextActivity(dto: CardReconcileDto["next_activity"]): NextCardActivity {
  switch (dto.kind) {
    case "scaffold_spec":
      return { kind: "scaffold_spec" };
    case "run_skill":
      return {
        kind: "run_skill",
        phase: dto.phase,
        skillName: dto.skill_name,
        promptSummary: dto.prompt_summary,
      };
    case "await_human_gate":
      return { kind: "await_human_gate", gate: dto.gate };
    case "test_run":
      return { kind: "test_run" };
    case "code_scan":
      return { kind: "code_scan" };
    case "trigger_auto_fix":
      return { kind: "trigger_auto_fix", reason: dto.reason };
    case "ready_for_review":
      return { kind: "ready_for_review" };
    case "record_homolog_deployment":
      return { kind: "record_homolog_deployment" };
    case "complete_homolog_validation":
      return { kind: "complete_homolog_validation" };
    case "promote_to_production":
      return { kind: "promote_to_production" };
    case "record_production_deployment":
      return { kind: "record_production_deployment" };
    case "complete_release":
      return { kind: "complete_release" };
    case "complete":
      return { kind: "complete" };
    case "wait_for_agent_slot":
      return { kind: "wait_for_agent_slot" };
    default: {
      const _exhaustive: never = dto;
      return _exhaustive;
    }
  }
}

export function mapCardReconcile(dto: CardReconcileDto): CardReconcile {
  return {
    phase: dto.phase,
    activePhases: dto.active_phases,
    skippedPhases: dto.skipped_phases,
    hasSpec: dto.has_spec,
    hasPlan: dto.has_plan,
    hasTasks: dto.has_tasks,
    hasPrompts: dto.has_prompts,
    pendingGate: dto.pending_gate ?? null,
    nextActivity: mapNextActivity(dto.next_activity),
  };
}

export function mapAgentRunSnapshot(dto: AgentRunSnapshotDto): AgentRunSnapshot {
  return {
    id: dto.id,
    cardId: dto.card_id,
    phase: dto.phase,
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
      return { kind: "failed", message: dto.message };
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
