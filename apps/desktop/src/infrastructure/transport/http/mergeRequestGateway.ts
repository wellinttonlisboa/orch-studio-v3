import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AskAgentAboutMergeRequestBody,
  MergeRequestCodeDto,
  MergeRequestDto,
  MergeRequestPageDto,
  MergeRequestPlanDto,
  MergeRequestSummaryDto,
  OpenedMergeRequestDto,
  OpenMergeRequestBody,
  ProjectHostDto,
  SaveHostKeyBody,
} from "@/infrastructure/generated/bindings";
import {
  mapMergeRequest,
  mapMergeRequestCode,
  mapMergeRequestPage,
  mapMergeRequestPlan,
  mapMergeRequestSummary,
  mapProjectHost,
} from "@/infrastructure/transport/mappers/mergeRequestMapper";
import { apiUrl, getJson, postJson, putJson, resolveApiBaseUrl } from "./client";

export function createHttpMergeRequestGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): MergeRequestGateway {
  const url = (projectId: string, path: string) =>
    apiUrl(`/api/projects/${encodeURIComponent(projectId)}/${path}`, baseUrl);
  const one = (projectId: string, number: number) => url(projectId, `merge-requests/${number}`);
  const ofCard = (projectId: string, cardId: string) =>
    url(projectId, `cards/${encodeURIComponent(cardId)}/merge-request`);
  return {
    kind,
    async getHost(projectId) {
      return mapProjectHost(await getJson<ProjectHostDto>(url(projectId, "code-host")));
    },
    async saveKey(projectId, address, key) {
      const body: SaveHostKeyBody = { address, key };
      await putJson(url(projectId, "code-host/key"), body);
    },
    async search(projectId, { view, text }, after) {
      const query = new URLSearchParams({ view, text: text.trim(), after: after ?? "" });
      const path = url(projectId, `merge-requests?${query}`);
      return mapMergeRequestPage(await getJson<MergeRequestPageDto>(path));
    },
    async read(projectId, number) {
      return mapMergeRequest(await getJson<MergeRequestDto>(one(projectId, number)));
    },
    async readCode(projectId, number) {
      const path = `${one(projectId, number)}/code`;
      return mapMergeRequestCode(await getJson<MergeRequestCodeDto>(path));
    },
    async askAgent(projectId, number, request) {
      const body: AskAgentAboutMergeRequestBody = request;
      await postJson(`${one(projectId, number)}/agent`, body);
    },
    async getOfCard(projectId, cardId) {
      const dto = await getJson<MergeRequestSummaryDto | null>(ofCard(projectId, cardId));
      return dto ? mapMergeRequestSummary(dto) : null;
    },
    async planOfCard(projectId, cardId) {
      const path = `${ofCard(projectId, cardId)}/plan`;
      return mapMergeRequestPlan(await getJson<MergeRequestPlanDto>(path));
    },
    async openOfCard(projectId, cardId, { title, description, targetBranch, draft }) {
      const body: OpenMergeRequestBody = {
        title,
        description,
        target_branch: targetBranch,
        draft,
      };
      return (await postJson<OpenedMergeRequestDto>(ofCard(projectId, cardId), body)).number;
    },
  };
}
