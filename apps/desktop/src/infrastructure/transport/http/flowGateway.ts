import type { FlowGateway } from "@/application/ports/flowGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  type AgentQuestionDto,
  type ApprovalDto,
  type CardWorktreeDto,
  type GateEvaluationDto,
  mapApproval,
  mapGateEvaluation,
  mapQuestion,
  mapWorktree,
} from "@/infrastructure/transport/mappers/flowMapper";

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

export function createHttpFlowGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): FlowGateway {
  return {
    kind,
    async evaluateGates(projectId, cardId) {
      const dto = await postJson<GateEvaluationDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/gates/evaluate`),
        {},
      );
      return mapGateEvaluation(dto);
    },
    async listApprovals(projectId, cardId) {
      const query = cardId ? `?card_id=${encodeURIComponent(cardId)}` : "";
      const list = await getJson<ApprovalDto[]>(
        projectPath(projectId, baseUrl, `/approvals${query}`),
      );
      return list.map(mapApproval);
    },
    async decideApproval(projectId, approvalId, decision, rationale) {
      const dto = await postJson<ApprovalDto>(
        projectPath(projectId, baseUrl, `/approvals/${encodeURIComponent(approvalId)}/decide`),
        { decision, decided_by: "desktop", rationale: rationale ?? null },
      );
      return mapApproval(dto);
    },
    async listQuestions(projectId, cardId) {
      const query = cardId ? `?card_id=${encodeURIComponent(cardId)}` : "";
      const list = await getJson<AgentQuestionDto[]>(
        projectPath(projectId, baseUrl, `/questions${query}`),
      );
      return list.map(mapQuestion);
    },
    async answerQuestion(projectId, questionId, answer) {
      const dto = await postJson<AgentQuestionDto>(
        projectPath(projectId, baseUrl, `/questions/${encodeURIComponent(questionId)}/answer`),
        { answer },
      );
      return mapQuestion(dto);
    },
    async dismissQuestion(projectId, questionId) {
      const dto = await postJson<AgentQuestionDto>(
        projectPath(projectId, baseUrl, `/questions/${encodeURIComponent(questionId)}/dismiss`),
        {},
      );
      return mapQuestion(dto);
    },
    async listWorktrees(projectId) {
      const list = await getJson<CardWorktreeDto[]>(projectPath(projectId, baseUrl, "/worktrees"));
      return list.map(mapWorktree);
    },
    async createWorktree(projectId, cardId) {
      const dto = await postJson<CardWorktreeDto>(projectPath(projectId, baseUrl, "/worktrees"), {
        card_id: cardId,
      });
      return mapWorktree(dto);
    },
    async removeWorktree(projectId, cardId, force) {
      const query = force ? "?force=true" : "";
      await deleteJson(
        projectPath(projectId, baseUrl, `/worktrees/${encodeURIComponent(cardId)}${query}`),
      );
    },
  };
}
