import type { CardGitGateway } from "@/application/ports/cardGitGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardGitDiffsDto, CardGitStatusDto } from "@/infrastructure/generated/bindings";
import { mapCardGitDiff } from "@/infrastructure/transport/mappers/cardGitDiffMapper";
import { mapCardGitStatus } from "@/infrastructure/transport/mappers/cardGitStatusMapper";
import { apiUrl, getJson, postJson, resolveApiBaseUrl } from "./client";

function cardGitPath(projectId: string, cardId: string, baseUrl: string, suffix: string): string {
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/git${suffix}`,
    baseUrl,
  );
}

/** HTTP adapter for git actions of a card worktree. */
export function createHttpCardGitGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): CardGitGateway {
  return {
    kind,
    async getStatus(projectId, cardId) {
      const dto = await getJson<CardGitStatusDto>(
        cardGitPath(projectId, cardId, baseUrl, "/status"),
      );
      return mapCardGitStatus(dto);
    },
    async getDiffs(projectId, cardId, path) {
      const query = path ? `?path=${encodeURIComponent(path)}` : "";
      const dto = await getJson<CardGitDiffsDto>(
        cardGitPath(projectId, cardId, baseUrl, `/diff${query}`),
      );
      return dto.diffs.map(mapCardGitDiff);
    },
    async stage(projectId, cardId, paths) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/stage"), { paths });
    },
    async unstage(projectId, cardId, paths) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/unstage"), { paths });
    },
    async discard(projectId, cardId, paths, confirm) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/discard"), { paths, confirm });
    },
    async commit(projectId, cardId, message) {
      const dto = await postJson<{ sha: string }>(
        cardGitPath(projectId, cardId, baseUrl, "/commit"),
        {
          message,
        },
      );
      return dto.sha;
    },
    async amend(projectId, cardId, message) {
      const dto = await postJson<{ sha: string }>(
        cardGitPath(projectId, cardId, baseUrl, "/amend"),
        {
          message,
        },
      );
      return dto.sha;
    },
    async commitAndPush(projectId, cardId, message) {
      const dto = await postJson<{ sha: string }>(
        cardGitPath(projectId, cardId, baseUrl, "/commit-and-push"),
        { message },
      );
      return dto.sha;
    },
    async push(projectId, cardId, force, confirmForce) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/push"), {
        force,
        confirm_force: confirmForce,
      });
    },
    async pull(projectId, cardId) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/pull"), {});
    },
    async fetch(projectId, cardId) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/fetch"), {});
    },
    async sync(projectId, cardId) {
      await postJson(cardGitPath(projectId, cardId, baseUrl, "/sync"), {});
    },
    async generateMessage(projectId, cardId) {
      const dto = await getJson<{ message: string }>(
        cardGitPath(projectId, cardId, baseUrl, "/message"),
      );
      return dto.message;
    },
    async openPr(projectId, cardId, input) {
      const dto = await postJson<{ number: number }>(
        cardGitPath(projectId, cardId, baseUrl, "/pr"),
        {
          title: input.title,
          description: input.description,
          draft: input.draft,
        },
      );
      return dto.number;
    },
  };
}
