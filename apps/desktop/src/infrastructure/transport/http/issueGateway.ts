import type { IssueGateway } from "@/application/ports/issueGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { IssueSearch } from "@/domain/issue/issueSearch";
import type {
  CardDto,
  CardIssueDto,
  IssueDto,
  IssueFiltersDto,
  IssuePageDto,
  IssueSourceDto,
  SaveIssueKeyBody,
  TrackerAccountDto,
} from "@/infrastructure/generated/bindings";
import {
  mapCardIssue,
  mapIssue,
  mapIssuePage,
  mapIssueSource,
  toSaveIssueSourceBody,
} from "@/infrastructure/transport/mappers/issueMapper";
import { apiUrl, getJson, postJson, putJson, resolveApiBaseUrl } from "./client";

function searchQuery(search: IssueSearch): string {
  const query = new URLSearchParams({ page: String(search.page), state: search.state });
  for (const name of ["text", "person", "kind", "version"] as const) {
    const value = search[name].trim();
    if (value) {
      query.set(name, value);
    }
  }
  return query.toString();
}

export function createHttpIssueGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): IssueGateway {
  const url = (projectId: string, path: string) =>
    apiUrl(`/api/projects/${encodeURIComponent(projectId)}/${path}`, baseUrl);
  const ofCard = (projectId: string, cardId: string) =>
    url(projectId, `cards/${encodeURIComponent(cardId)}/issue`);
  return {
    kind,
    async getSource(projectId) {
      const dto = await getJson<IssueSourceDto | null>(url(projectId, "issue-source"));
      return dto ? mapIssueSource(dto) : null;
    },
    async saveSource(projectId, choice) {
      const body = toSaveIssueSourceBody(choice);
      const dto = await putJson<IssueSourceDto | null>(url(projectId, "issue-source"), body);
      return dto ? mapIssueSource(dto) : null;
    },
    saveKey(projectId, address, key) {
      const body: SaveIssueKeyBody = { address, key };
      return putJson<TrackerAccountDto>(url(projectId, "issue-source/key"), body);
    },
    getAccount(projectId) {
      return getJson<TrackerAccountDto>(url(projectId, "issue-source/account"));
    },
    getFilters(projectId) {
      return getJson<IssueFiltersDto>(url(projectId, "issue-filters"));
    },
    async search(projectId, search) {
      const path = `issues?${searchQuery(search)}`;
      return mapIssuePage(await getJson<IssuePageDto>(url(projectId, path)));
    },
    async read(projectId, number) {
      return mapIssue(await getJson<IssueDto>(url(projectId, `issues/${number}`)));
    },
    async createCard(projectId, number, ownerHandle) {
      const body = { owner_handle: ownerHandle };
      return (await postJson<CardDto>(url(projectId, `issues/${number}/card`), body)).id;
    },
    async getCardIssue(projectId, cardId) {
      const dto = await getJson<CardIssueDto | null>(ofCard(projectId, cardId));
      return dto ? mapCardIssue(dto) : null;
    },
    async decideChange(projectId, cardId, take) {
      await postJson<void>(ofCard(projectId, cardId), { take });
    },
  };
}
