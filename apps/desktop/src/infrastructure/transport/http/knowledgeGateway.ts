import type {
  AdrWriteInput,
  KnowledgeGateway,
  MemoryWriteInput,
  RuleWriteInput,
} from "@/application/ports/knowledgeGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AdrDto, MemoryDto, RuleDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapAdr, mapMemory, mapRule } from "@/infrastructure/transport/mappers/knowledgeMapper";

function collectionPath(projectId: string, baseUrl: string, segment: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/knowledge/${segment}`, baseUrl);
}

function itemPath(projectId: string, baseUrl: string, segment: string, itemId: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/knowledge/${segment}/${encodeURIComponent(itemId)}`,
    baseUrl,
  );
}

function adrBody(input: AdrWriteInput) {
  return {
    title: input.title,
    context: input.context,
    decision: input.decision,
    consequences: input.consequences,
    ...(input.status ? { status: input.status } : {}),
  };
}

function ruleBody(input: RuleWriteInput) {
  return {
    name: input.name,
    description: input.description,
    severity: input.severity,
    scope: input.scope,
    pattern: input.pattern,
  };
}

function memoryBody(input: MemoryWriteInput) {
  return {
    title: input.title,
    content: input.content,
    tags: input.tags,
    source: input.source,
    kind: input.kind,
  };
}

export function createHttpKnowledgeGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): KnowledgeGateway {
  return {
    kind,
    async listAdrs(projectId) {
      const dtos = await getJson<AdrDto[]>(collectionPath(projectId, baseUrl, "adrs"));
      return dtos.map(mapAdr);
    },
    async createAdr(projectId, input) {
      const dto = await postJson<AdrDto>(
        collectionPath(projectId, baseUrl, "adrs"),
        adrBody(input),
      );
      return mapAdr(dto);
    },
    async updateAdr(projectId, adrId, input) {
      await putJson(itemPath(projectId, baseUrl, "adrs", adrId), adrBody(input));
    },
    async deleteAdr(projectId, adrId) {
      await deleteJson(itemPath(projectId, baseUrl, "adrs", adrId));
    },
    async listRules(projectId) {
      const dtos = await getJson<RuleDto[]>(collectionPath(projectId, baseUrl, "rules"));
      return dtos.map(mapRule);
    },
    async createRule(projectId, input) {
      const dto = await postJson<RuleDto>(
        collectionPath(projectId, baseUrl, "rules"),
        ruleBody(input),
      );
      return mapRule(dto);
    },
    async updateRule(projectId, ruleId, input) {
      await putJson(itemPath(projectId, baseUrl, "rules", ruleId), ruleBody(input));
    },
    async deleteRule(projectId, ruleId) {
      await deleteJson(itemPath(projectId, baseUrl, "rules", ruleId));
    },
    async listMemories(projectId, tag) {
      const base = collectionPath(projectId, baseUrl, "memories");
      const url = tag?.trim() ? `${base}?tag=${encodeURIComponent(tag.trim())}` : base;
      const dtos = await getJson<MemoryDto[]>(url);
      return dtos.map(mapMemory);
    },
    async createMemory(projectId, input) {
      const dto = await postJson<MemoryDto>(
        collectionPath(projectId, baseUrl, "memories"),
        memoryBody(input),
      );
      return mapMemory(dto);
    },
    async updateMemory(projectId, memoryId, input) {
      await putJson(itemPath(projectId, baseUrl, "memories", memoryId), memoryBody(input));
    },
    async deleteMemory(projectId, memoryId) {
      await deleteJson(itemPath(projectId, baseUrl, "memories", memoryId));
    },
  };
}
