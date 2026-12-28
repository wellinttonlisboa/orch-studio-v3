import type {
  AdrWriteInput,
  KnowledgeGateway,
  RuleWriteInput,
} from "@/application/ports/knowledgeGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AdrDto,
  DocumentSourcesDto,
  ForgetUnansweredSearchDto,
  FoundKnowledgeDto,
  MemoryChoicesDto,
  MemoryDto,
  MemoryInputDto,
  MemoryProposalDto,
  MemoryProposalInputDto,
  MemorySettingsDto,
  RuleDto,
  SubjectReadingDto,
  UnansweredSearchDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAdr,
  mapKnownPiece,
  mapMemory,
  mapMemoryProposal,
  mapMemorySettings,
  mapRule,
  mapSubjectReading,
  mapUnansweredSearch,
} from "@/infrastructure/transport/mappers/knowledgeMapper";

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

export function createHttpKnowledgeGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): KnowledgeGateway {
  const choices = (projectId: string | null) => {
    const level = projectId === null ? "" : `?project_id=${encodeURIComponent(projectId)}`;
    return apiUrl(`/api/memory-choices${level}`, baseUrl);
  };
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
    async listMemories(projectId) {
      return (await getJson<MemoryDto[]>(collectionPath(projectId, baseUrl, "memories"))).map(
        mapMemory,
      );
    },
    async createMemory(projectId, { owner, kind: own, text }) {
      const body: MemoryInputDto = { owner, kind: own, text };
      return mapMemory(
        await postJson<MemoryDto>(collectionPath(projectId, baseUrl, "memories"), body),
      );
    },
    async updateMemory(projectId, memoryId, { owner, kind: own, text }) {
      const body: MemoryInputDto = { owner, kind: own, text };
      await putJson(itemPath(projectId, baseUrl, "memories", memoryId), body);
    },
    async deleteMemory(projectId, memoryId) {
      await deleteJson(itemPath(projectId, baseUrl, "memories", memoryId));
    },
    async listProposals(projectId) {
      const path = collectionPath(projectId, baseUrl, "proposals");
      return (await getJson<MemoryProposalDto[]>(path)).map(mapMemoryProposal);
    },
    async keepProposal(projectId, id) {
      await postJson(`${itemPath(projectId, baseUrl, "proposals", id)}/keep`, {});
    },
    async discardProposal(projectId, id) {
      await deleteJson(itemPath(projectId, baseUrl, "proposals", id));
    },
    async correctProposal(projectId, id, { kind: own, text }) {
      const body: MemoryProposalInputDto = { kind: own, text };
      await putJson(itemPath(projectId, baseUrl, "proposals", id), body);
    },
    async search(projectId, text) {
      const path = collectionPath(projectId, baseUrl, "search");
      const found = await getJson<FoundKnowledgeDto[]>(`${path}?text=${encodeURIComponent(text)}`);
      return found.map(mapKnownPiece);
    },
    documentSources: (projectId) =>
      getJson<DocumentSourcesDto>(collectionPath(projectId, baseUrl, "documents")),
    saveDocumentSources: (projectId, paths) =>
      putJson<DocumentSourcesDto>(collectionPath(projectId, baseUrl, "documents"), { paths }),
    async memorySettings(projectId) {
      return mapMemorySettings(await getJson<MemorySettingsDto>(choices(projectId)));
    },
    async saveMemorySettings(projectId, { remember, learn, subjects, subjectsCli }) {
      const body: MemoryChoicesDto = {
        remember,
        learn,
        subjects,
        subjects_cli: subjectsCli,
      };
      return mapMemorySettings(await putJson<MemorySettingsDto>(choices(projectId), body));
    },
    async subjectReading(projectId) {
      const level = projectId === null ? "" : `?project_id=${encodeURIComponent(projectId)}`;
      return mapSubjectReading(
        await getJson<SubjectReadingDto>(apiUrl(`/api/subject-reading${level}`, baseUrl)),
      );
    },
    async fetchModel() {
      await postJson(apiUrl("/api/subject-reading/model", baseUrl), {});
    },
    async removeModel() {
      await deleteJson(apiUrl("/api/subject-reading/model", baseUrl));
    },
    async readAgain() {
      await postJson(apiUrl("/api/subject-reading/retry", baseUrl), {});
    },
    async listUnanswered(projectId) {
      const path = collectionPath(projectId, baseUrl, "unanswered");
      return (await getJson<UnansweredSearchDto[]>(path)).map(mapUnansweredSearch);
    },
    async forgetUnanswered(projectId, text) {
      const body: ForgetUnansweredSearchDto = { text };
      await postJson(`${collectionPath(projectId, baseUrl, "unanswered")}/forget`, body);
    },
  };
}
