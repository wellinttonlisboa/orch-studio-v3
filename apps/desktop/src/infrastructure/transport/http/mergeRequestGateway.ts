import type { MergeRequestGateway } from "@/application/ports/mergeRequestGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AskAgentAboutCommitBody,
  AskAgentAboutMergeRequestBody,
  CardChangesDto,
  FileDiffDto,
  MergeRequestCodeDto,
  MergeRequestDto,
  MergeRequestPageDto,
  MergeRequestSummaryDto,
  OpenedMergeRequestDto,
  OpenMergeRequestBody,
  ProjectHostDto,
  SaveHostKeyBody,
  SendCardChangesBody,
} from "@/infrastructure/generated/bindings";
import {
  mapCardChanges,
  mapFileDiff,
  mapMergeRequest,
  mapMergeRequestCode,
  mapMergeRequestPage,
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
  const changes = (projectId: string, cardId: string) =>
    url(projectId, `cards/${encodeURIComponent(cardId)}/changes`);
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
    async getChanges(projectId, cardId) {
      return mapCardChanges(await getJson<CardChangesDto>(changes(projectId, cardId)));
    },
    async readChange(projectId, cardId, path) {
      const file = `${changes(projectId, cardId)}/file?${new URLSearchParams({ path })}`;
      return mapFileDiff(await getJson<FileDiffDto>(file));
    },
    async sendChanges(projectId, cardId, own) {
      const body: SendCardChangesBody = own;
      await postJson(changes(projectId, cardId), body);
    },
    async bringBranch(projectId, cardId) {
      await postJson(`${changes(projectId, cardId)}/bring`, {});
    },
    async askAgentAboutCommit(projectId, cardId, output) {
      const body: AskAgentAboutCommitBody = { output };
      await postJson(`${changes(projectId, cardId)}/agent`, body);
    },
    async openOfCard(projectId, cardId, { title, description, targetBranch, draft, commit }) {
      const body: OpenMergeRequestBody = {
        title,
        description,
        target_branch: targetBranch,
        draft,
        commit,
      };
      return (await postJson<OpenedMergeRequestDto>(ofCard(projectId, cardId), body)).number;
    },
  };
}
