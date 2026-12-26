import type { NextCardActivity } from "@/domain/board/cardReconcile";
import type { NextCardActivityDto } from "@/infrastructure/generated/bindings";

export function mapNextCardActivity(dto: NextCardActivityDto): NextCardActivity {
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
