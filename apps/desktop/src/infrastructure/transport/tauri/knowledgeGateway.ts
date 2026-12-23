import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { createHttpKnowledgeGateway } from "@/infrastructure/transport/http/knowledgeGateway";
import { mapAdr, mapMemory, mapRule } from "@/infrastructure/transport/mappers/knowledgeMapper";

/** Rule and memory mutations beyond create/list use HTTP when IPC lacks them. */
export function createTauriKnowledgeGateway(kind: TransportKind): KnowledgeGateway {
  const http = createHttpKnowledgeGateway(kind);

  return {
    kind,
    async listAdrs(projectId) {
      const dtos = await commands.listAdrs(projectId);
      return dtos.map(mapAdr);
    },
    async createAdr(projectId, input) {
      const dto = await commands.createAdr(
        projectId,
        input.title,
        input.context,
        input.decision,
        input.consequences,
      );
      return mapAdr(dto);
    },
    async updateAdr(projectId, adrId, input) {
      await commands.updateAdr(
        projectId,
        adrId,
        input.title,
        input.context,
        input.decision,
        input.consequences,
        input.status ?? null,
      );
    },
    async deleteAdr(projectId, adrId) {
      await commands.deleteAdr(projectId, adrId);
    },
    async listRules(projectId) {
      const dtos = await commands.listRules(projectId);
      return dtos.map(mapRule);
    },
    async createRule(projectId, input) {
      const dto = await commands.createRule(
        projectId,
        input.name,
        input.description,
        input.severity,
        input.scope,
        input.pattern,
      );
      return mapRule(dto);
    },
    updateRule(projectId, ruleId, input) {
      return http.updateRule(projectId, ruleId, input);
    },
    deleteRule(projectId, ruleId) {
      return http.deleteRule(projectId, ruleId);
    },
    async listMemories(projectId, tag) {
      const dtos = await commands.listMemories(projectId, tag?.trim() ? tag.trim() : null);
      return dtos.map(mapMemory);
    },
    async createMemory(projectId, input) {
      const dto = await commands.createMemory(
        projectId,
        input.title,
        input.content,
        input.tags,
        input.source,
        input.kind,
      );
      return mapMemory(dto);
    },
    updateMemory(projectId, memoryId, input) {
      return http.updateMemory(projectId, memoryId, input);
    },
    deleteMemory(projectId, memoryId) {
      return http.deleteMemory(projectId, memoryId);
    },
  };
}
