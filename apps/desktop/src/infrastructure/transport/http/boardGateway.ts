import type {
  BoardGateway,
  BoardProjectionFilters,
  CreateBoardCardInput,
  TransitionCardJourneyStepInput,
} from "@/application/ports/boardGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { CardStatus } from "@/domain/board/cardStatus";
import type {
  BoardDto,
  BoardProjectionDto,
  CardDto,
  CardJourneyDto,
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

function projectPath(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

function projectV3Path(projectId: string, baseUrl: string, suffix: string): string {
  return apiUrl(`/api/v3/projects/${encodeURIComponent(projectId)}${suffix}`, baseUrl);
}

function projectionQuery(filters: BoardProjectionFilters): string {
  const params = new URLSearchParams();
  if (filters.groupBy) {
    params.set("group_by", filters.groupBy);
  }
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
      const dto = await postJson<CardDto>(projectPath(projectId, baseUrl, "/board/cards"), {
        title: input.title,
        card_type: input.cardType ?? null,
        card_size: input.cardSize ?? null,
        sprint_id: input.sprintId ?? null,
        base_branch_override: input.baseBranchOverride ?? null,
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
    async getBoardProjection(projectId, filters) {
      const dto = await getJson<BoardProjectionDto>(
        `${projectV3Path(projectId, baseUrl, "/board/projection")}${projectionQuery(filters)}`,
      );
      return mapBoardProjection(dto);
    },
    async getCardJourney(projectId, cardId) {
      const dto = await getJson<CardJourneyDto>(
        projectV3Path(projectId, baseUrl, `/board/cards/${encodeURIComponent(cardId)}/journey`),
      );
      return mapCardJourney(dto);
    },
    async transitionJourneyStep(projectId, cardId, input: TransitionCardJourneyStepInput) {
      const dto = await postJson<CardDto>(
        projectV3Path(
          projectId,
          baseUrl,
          `/board/cards/${encodeURIComponent(cardId)}/journey/transition`,
        ),
        { step: input.step, reopen: input.reopen ?? false },
      );
      return mapBoardCard(dto);
    },
  };
}
