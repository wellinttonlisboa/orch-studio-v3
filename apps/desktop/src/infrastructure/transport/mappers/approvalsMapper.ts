import type {
  EvaluateInteractivePermissionInput,
  EvaluateInteractivePermissionResult,
  InteractiveApproval,
  InteractiveApprovalDecision,
} from "@/domain/permissions/interactiveApproval";
import type {
  DecideInteractiveApprovalBody,
  EvaluateInteractivePermissionBody,
  EvaluateInteractivePermissionResultDto,
  InteractiveApprovalDto,
} from "@/infrastructure/generated/bindings";

export function mapInteractiveApproval(dto: InteractiveApprovalDto): InteractiveApproval {
  return {
    id: dto.id,
    projectId: dto.project_id ?? null,
    agentProfileSlug: dto.agent_profile_slug,
    stage: dto.stage,
    actionKind: dto.action_kind as InteractiveApproval["actionKind"],
    target: dto.target,
    commandOrDetail: dto.command_or_detail ?? null,
    riskRationale: dto.risk_rationale,
    permissionCeilingMode:
      dto.permission_ceiling_mode as InteractiveApproval["permissionCeilingMode"],
    status: dto.status as InteractiveApproval["status"],
    sessionGrantActive: dto.session_grant_active,
    decidedBy: dto.decided_by ?? null,
    decisionRationale: dto.decision_rationale ?? null,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
  };
}

export function toEvaluateInteractivePermissionBody(
  input: EvaluateInteractivePermissionInput,
): EvaluateInteractivePermissionBody {
  return {
    project_id: input.projectId,
    agent_profile_slug: input.agentProfileSlug,
    stage: input.stage,
    action_kind: input.actionKind,
    target: input.target,
    command_or_detail: input.commandOrDetail,
    risk_rationale: input.riskRationale,
  };
}

export function mapEvaluateInteractivePermissionResult(
  dto: EvaluateInteractivePermissionResultDto,
): EvaluateInteractivePermissionResult {
  return {
    allowed: dto.outcome === "allowed",
    approval: dto.approval ? mapInteractiveApproval(dto.approval) : null,
  };
}

export function toDecideInteractiveApprovalBody(
  decision: InteractiveApprovalDecision,
  rationale?: string | null,
): DecideInteractiveApprovalBody {
  return {
    decision,
    decided_by: "desktop",
    rationale: rationale ?? null,
  };
}
