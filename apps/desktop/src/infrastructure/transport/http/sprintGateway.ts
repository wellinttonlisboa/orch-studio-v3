import type {
  CreateSprintInput,
  SprintCard,
  SprintGateway,
  UpdateSprintInput,
} from "@/application/ports/sprintGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SprintScope } from "@/domain/sprints/sprintScope";
import type { SprintDto, SprintReportDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapSprint, mapSprintReport } from "@/infrastructure/transport/mappers/sprintMapper";

function sprintCollectionPath(
  scope: SprintScope,
  projectId: string | null,
  baseUrl: string,
): string {
  if (scope === "global") {
    return apiUrl("/api/sprints/global", baseUrl);
  }
  return apiUrl(`/api/projects/${encodeURIComponent(projectId ?? "")}/sprints`, baseUrl);
}

function sprintItemPath(
  scope: SprintScope,
  projectId: string | null,
  sprintId: string,
  baseUrl: string,
  suffix = "",
): string {
  if (scope === "global") {
    return apiUrl(`/api/sprints/global/${encodeURIComponent(sprintId)}${suffix}`, baseUrl);
  }
  return apiUrl(
    `/api/projects/${encodeURIComponent(projectId ?? "")}/sprints/${encodeURIComponent(sprintId)}${suffix}`,
    baseUrl,
  );
}

function bodyFromInput(input: CreateSprintInput | UpdateSprintInput) {
  return {
    name: input.name,
    goal: input.goal,
    start_date_unix_ms: input.startDateUnixMs,
    end_date_unix_ms: input.endDateUnixMs,
    ...("status" in input && input.status !== undefined ? { status: input.status } : {}),
  };
}

function cardBody(card: SprintCard) {
  return { card_project_id: card.projectId, card_id: card.cardId };
}

export function createHttpSprintGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SprintGateway {
  return {
    kind,
    async listSprints(scope, projectId) {
      const dtos = await getJson<SprintDto[]>(
        sprintCollectionPath(scope, projectId ?? null, baseUrl),
      );
      return dtos.map(mapSprint);
    },
    async createSprint(scope, projectId, input) {
      const dto = await postJson<SprintDto>(
        sprintCollectionPath(scope, projectId, baseUrl),
        bodyFromInput(input),
      );
      return mapSprint(dto);
    },
    async updateSprint(scope, projectId, sprintId, input) {
      await putJson(sprintItemPath(scope, projectId, sprintId, baseUrl), bodyFromInput(input));
    },
    async deleteSprint(scope, projectId, sprintId) {
      await deleteJson(sprintItemPath(scope, projectId, sprintId, baseUrl));
    },
    async linkCard(scope, projectId, sprintId, card) {
      await postJson(sprintItemPath(scope, projectId, sprintId, baseUrl, "/link"), cardBody(card));
    },
    async unlinkCard(scope, projectId, sprintId, card) {
      await postJson(
        sprintItemPath(scope, projectId, sprintId, baseUrl, "/unlink"),
        cardBody(card),
      );
    },
    async getSprintReport(scope, projectId, sprintId) {
      const dto = await getJson<SprintReportDto>(
        sprintItemPath(scope, projectId, sprintId, baseUrl, "/report"),
      );
      return mapSprintReport(dto);
    },
  };
}
