import type {
  BoardGateway,
  BoardProjectionFilters,
  CreateBoardCardInput,
} from "@/application/ports/boardGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  BoardDto,
  BoardProjectionDto,
  CardDto,
  CardJourneyDto,
  CardPipelineDto,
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
  mapBoard,
  mapBoardCard,
  mapBoardProjection,
  mapCardJourney,
} from "@/infrastructure/transport/mappers/boardMapper";
import { mapCardPipeline } from "@/infrastructure/transport/mappers/mapCardPipeline";

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

function projectionQuery(filters: BoardProjectionFilters): string {
  const params = new URLSearchParams();
  if (filters.ownership) {
    params.set("ownership", filters.ownership);
  }
  if (filters.search?.trim()) {
    params.set("search", filters.search.trim());
  }
  if (filters.labelId) {
    params.set("label_id", filters.labelId);
  }
  if (filters.viewerHandle?.trim()) {
    params.set("viewer_handle", filters.viewerHandle.trim());
  }
  const query = params.toString();
  return query ? `?${query}` : "";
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
    async createCard(projectId, input: CreateBoardCardInput) {
      const dto = await postJson<CardDto>(projectPath(projectId, baseUrl, "/cards"), {
        title: input.title,
        card_size: input.cardSize ?? null,
        sprint_id: input.sprintId ?? null,
        base_branch_override: input.baseBranchOverride ?? null,
      });
      return mapBoardCard(dto);
    },
    async updateCard(projectId, cardId, input) {
      await putJson(projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}`), {
        title: input.title,
        description: input.description ?? null,
        card_size: input.cardSize ?? null,
        label_ids: input.labelIds ?? null,
      });
    },
    async deleteCard(projectId, cardId) {
      await deleteJson(projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}`));
    },
    async getBoardProjection(projectId, filters) {
      const dto = await getJson<BoardProjectionDto>(
        `${projectPath(projectId, baseUrl, "/board/projection")}${projectionQuery(filters)}`,
      );
      return mapBoardProjection(dto);
    },
    async getCardJourney(projectId, cardId) {
      const dto = await getJson<CardJourneyDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/journey`),
      );
      return mapCardJourney(dto);
    },
    async getCardPipeline(projectId, cardId) {
      const dto = await getJson<CardPipelineDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/pipeline`),
      );
      return mapCardPipeline(dto);
    },
    async transitionStage(projectId, cardId, stage) {
      const dto = await postJson<CardDto>(
        projectPath(projectId, baseUrl, `/cards/${encodeURIComponent(cardId)}/journey/transition`),
        { stage },
      );
      return mapBoardCard(dto);
    },
  };
}
