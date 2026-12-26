import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  EvaluateInteractivePermissionInput,
  EvaluateInteractivePermissionResult,
  InteractiveApproval,
  InteractiveApprovalDecision,
  InteractiveApprovalStatus,
} from "@/domain/permissions/interactiveApproval";

export type ListInteractiveApprovalsFilter = {
  projectId?: string | null;
  status?: InteractiveApprovalStatus;
};

/** Port for PR-02 interactive permission approvals. */
export interface ApprovalsGateway {
  readonly kind: TransportKind;
  listApprovals(filter?: ListInteractiveApprovalsFilter): Promise<InteractiveApproval[]>;
  evaluatePermission(
    input: EvaluateInteractivePermissionInput,
  ): Promise<EvaluateInteractivePermissionResult>;
  decideApproval(
    approvalId: string,
    decision: InteractiveApprovalDecision,
    rationale?: string | null,
  ): Promise<InteractiveApproval>;
  subscribeApprovalEvents(onEvent: () => void): () => void;
}
