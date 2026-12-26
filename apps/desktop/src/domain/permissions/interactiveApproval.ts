/** Interactive permission gate awaiting or reflecting a human decision. */
export type InteractiveApprovalStatus = "pending" | "approved" | "denied" | "expired";

export type InteractiveApprovalDecision = "approve_once" | "approve_for_session" | "deny";

export type RequestedActionKind =
  "file_write" | "shell_command" | "git_push" | "merge_pr" | "deploy_release" | "secret_access";

export type PermissionMode = "read_only" | "workspace_write" | "approval_required";

export interface InteractiveApproval {
  id: string;
  projectId: string | null;
  agentProfileSlug: string;
  stage: string;
  actionKind: RequestedActionKind;
  target: string;
  commandOrDetail: string | null;
  riskRationale: string;
  permissionCeilingMode: PermissionMode;
  status: InteractiveApprovalStatus;
  sessionGrantActive: boolean;
  decidedBy: string | null;
  decisionRationale: string | null;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}

/** Server-side permission evaluation that may create a pending approval. */
export interface EvaluateInteractivePermissionInput {
  projectId: string | null;
  agentProfileSlug: string;
  stage: string;
  actionKind: RequestedActionKind;
  target: string;
  commandOrDetail: string | null;
  riskRationale: string;
}

export interface EvaluateInteractivePermissionResult {
  allowed: boolean;
  approval: InteractiveApproval | null;
}
