import type {
  ListStageHooksParams,
  StageHooksGateway,
} from "@/application/ports/stageHooksGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { UpsertStageHookInput } from "@/domain/stageHook/stageHook";
import type { StageHookDto, StageHookExecutionDto } from "@/infrastructure/generated/bindings";
import {
  mapStageHook,
  mapStageHookExecution,
  toUpsertStageHookBody,
} from "@/infrastructure/transport/mappers/stageHookMapper";
import { apiUrl, deleteJson, getJson, putJson, resolveApiBaseUrl } from "./client";

function hooksListUrl(baseUrl: string, params: ListStageHooksParams): string {
  const search = new URLSearchParams();
  if (params.projectId) {
    search.set("project_id", params.projectId);
  }
  if (params.stage) {
    search.set("stage", params.stage);
  }
  if (params.timing) {
    search.set("timing", params.timing);
  }
  const qs = search.toString();
  return apiUrl(`/api/stage-hooks${qs ? `?${qs}` : ""}`, baseUrl);
}

export function createHttpStageHooksGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): StageHooksGateway {
  return {
    kind,
    async listStageHooks(params) {
      const list = await getJson<StageHookDto[]>(hooksListUrl(baseUrl, params));
      return list.map(mapStageHook);
    },
    async upsertStageHook(input: UpsertStageHookInput) {
      const dto = await putJson<StageHookDto>(
        apiUrl("/api/stage-hooks", baseUrl),
        toUpsertStageHookBody(input),
      );
      return mapStageHook(dto);
    },
    async deleteStageHook(hookId, projectId) {
      const level = projectId === null ? "" : `?project_id=${encodeURIComponent(projectId)}`;
      await deleteJson(apiUrl(`/api/stage-hooks/${encodeURIComponent(hookId)}${level}`, baseUrl));
    },
    async listCardStageHookExecutions(projectId, cardId, limit = 20) {
      const list = await getJson<StageHookExecutionDto[]>(
        apiUrl(
          `/api/projects/${encodeURIComponent(projectId)}/cards/${encodeURIComponent(cardId)}/stage-hook-executions?limit=${limit}`,
          baseUrl,
        ),
      );
      return list.map(mapStageHookExecution);
    },
  };
}
