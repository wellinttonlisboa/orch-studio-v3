import type { KnowledgeGateway } from "@/application/ports/knowledgeGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapAdr,
  mapMemory,
  mapRule,
  toUpdateAdrInput,
  toUpdateMemoryInput,
  toUpdateRuleInput,
} from "@/infrastructure/transport/mappers/knowledgeMapper";

export function createTauriKnowledgeGateway(kind: TransportKind): KnowledgeGateway {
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
      await commands.updateAdr(projectId, adrId, toUpdateAdrInput(input));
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
    async updateRule(projectId, ruleId, input) {
      await commands.updateRule(projectId, ruleId, toUpdateRuleInput(input));
    },
    async deleteRule(projectId, ruleId) {
      await commands.deleteRule(projectId, ruleId);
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
    async updateMemory(projectId, memoryId, input) {
      await commands.updateMemory(projectId, memoryId, toUpdateMemoryInput(input));
    },
    async deleteMemory(projectId, memoryId) {
      await commands.deleteMemory(projectId, memoryId);
    },
  };
}
