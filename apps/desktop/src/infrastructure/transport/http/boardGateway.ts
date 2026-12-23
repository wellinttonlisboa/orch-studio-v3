import type { BoardGateway } from "@/application/ports/boardGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardStatus } from "@/domain/board/cardStatus";
import type { BoardDto, CardDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapBoard, mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

export function createHttpBoardGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): BoardGateway {
  return {
    kind,
    async getBoard(projectId) {
      const dto = await getJson<BoardDto>(projectPath(projectId, baseUrl, "/board"));
      return mapBoard(dto);
    },
    async createCard(projectId, title) {
      const dto = await postJson<CardDto>(projectPath(projectId, baseUrl, "/board/cards"), {
        title,
      });
      return mapBoardCard(dto);
    },
    async updateCard(projectId, cardId, title, description) {
      await putJson(projectPath(projectId, baseUrl, `/board/cards/${encodeURIComponent(cardId)}`), {
        title,
        description: description ?? null,
      });
    },
    async moveCard(projectId, cardId, status: CardStatus) {
      await postJson(
        projectPath(projectId, baseUrl, `/board/cards/${encodeURIComponent(cardId)}/move`),
        { status },
      );
    },
    async deleteCard(projectId, cardId) {
      await deleteJson(
        projectPath(projectId, baseUrl, `/board/cards/${encodeURIComponent(cardId)}`),
      );
    },
  };
}
