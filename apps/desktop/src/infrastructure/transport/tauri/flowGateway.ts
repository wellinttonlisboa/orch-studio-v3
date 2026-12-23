import type { FlowGateway } from "@/application/ports/flowGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapApproval,
  mapGateEvaluation,
  mapQuestion,
  mapWorktree,
} from "@/infrastructure/transport/mappers/flowMapper";

export function createTauriFlowGateway(kind: TransportKind): FlowGateway {
  return {
    kind,
    async evaluateGates(projectId, cardId) {
      const dto = await commands.evaluateCardGates(projectId, cardId, null);
      return mapGateEvaluation(dto);
    },
    async listApprovals(projectId, cardId) {
      const list = await commands.listApprovals(projectId, cardId ?? null);
      return list.map(mapApproval);
    },
    async decideApproval(projectId, approvalId, decision, rationale) {
      const dto = await commands.decideApproval(projectId, approvalId, {
        decision,
        decided_by: "desktop",
        rationale: rationale ?? null,
      });
      return mapApproval(dto);
    },
    async listQuestions(projectId, cardId) {
      const list = await commands.listAgentQuestions(projectId, cardId ?? null);
      return list.map(mapQuestion);
    },
    async answerQuestion(projectId, questionId, answer) {
      const dto = await commands.answerAgentQuestion(projectId, questionId, { answer });
      return mapQuestion(dto);
    },
    async dismissQuestion(projectId, questionId) {
      const dto = await commands.dismissAgentQuestion(projectId, questionId);
      return mapQuestion(dto);
    },
    async listWorktrees(projectId) {
      const list = await commands.listWorktrees(projectId);
      return list.map(mapWorktree);
    },
    async createWorktree(projectId, cardId) {
      const dto = await commands.createCardWorktree(projectId, cardId);
      return mapWorktree(dto);
    },
    async removeWorktree(projectId, cardId, force) {
      await commands.removeCardWorktree(projectId, cardId, force);
    },
  };
}
