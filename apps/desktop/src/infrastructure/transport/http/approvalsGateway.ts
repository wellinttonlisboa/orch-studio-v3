import type {
  ApprovalsGateway,
  ListInteractiveApprovalsFilter,
} from "@/application/ports/approvalsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { EvaluateInteractivePermissionInput } from "@/domain/permissions/interactiveApproval";
import type {
  EvaluateInteractivePermissionResultDto,
  InteractiveApprovalDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapEvaluateInteractivePermissionResult,
  mapInteractiveApproval,
  toDecideInteractiveApprovalBody,
  toEvaluateInteractivePermissionBody,
} from "@/infrastructure/transport/mappers/approvalsMapper";

function listApprovalsUrl(baseUrl: string, filter?: ListInteractiveApprovalsFilter): string {
  const params = new URLSearchParams();
  if (filter?.projectId) {
    params.set("project_id", filter.projectId);
  }
  if (filter?.status) {
    params.set("status", filter.status);
  }
  const query = params.toString();
  return apiUrl(`/api/v3/approvals${query ? `?${query}` : ""}`, baseUrl);
}

export function createHttpApprovalsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ApprovalsGateway {
  return {
    kind,
    async listApprovals(filter) {
      const dtos = await getJson<InteractiveApprovalDto[]>(listApprovalsUrl(baseUrl, filter));
      return dtos.map(mapInteractiveApproval);
    },
    async evaluatePermission(input: EvaluateInteractivePermissionInput) {
      const dto = await postJson<EvaluateInteractivePermissionResultDto>(
        apiUrl("/api/v3/approvals", baseUrl),
        toEvaluateInteractivePermissionBody(input),
      );
      return mapEvaluateInteractivePermissionResult(dto);
    },
    async decideApproval(approvalId, decision, rationale) {
      const dto = await postJson<InteractiveApprovalDto>(
        apiUrl(`/api/v3/approvals/${encodeURIComponent(approvalId)}/decide`, baseUrl),
        toDecideInteractiveApprovalBody(decision, rationale),
      );
      return mapInteractiveApproval(dto);
    },
    subscribeApprovalEvents(onEvent) {
      const url = apiUrl("/api/v3/events/approvals", resolveApiBaseUrl());
      const source = new EventSource(url);
      const handler = () => onEvent();
      source.addEventListener("approval_created", handler);
      source.addEventListener("approval_decided", handler);
      return () => {
        source.close();
      };
    },
  };
}
