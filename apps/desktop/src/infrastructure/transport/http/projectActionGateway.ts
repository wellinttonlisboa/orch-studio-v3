import type { ProjectActionGateway } from "@/application/ports/projectActionGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectActionDto, TerminalDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapProjectAction,
  toSaveActionBody,
} from "@/infrastructure/transport/mappers/projectActionMapper";
import { mapTerminal, toPlaceDto } from "@/infrastructure/transport/mappers/terminalMapper";

export function createHttpProjectActionGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectActionGateway {
  const url = (projectId: string, path = "") =>
    apiUrl(`/api/projects/${encodeURIComponent(projectId)}/actions${path}`, baseUrl);
  return {
    kind,
    async list(projectId) {
      return (await getJson<ProjectActionDto[]>(url(projectId))).map(mapProjectAction);
    },
    async save(projectId, action) {
      await putJson(url(projectId, `/${encodeURIComponent(action.id)}`), toSaveActionBody(action));
    },
    async remove(projectId, actionId) {
      await deleteJson(url(projectId, `/${encodeURIComponent(actionId)}`));
    },
    async run(projectId, actionId, place) {
      const path = `/${encodeURIComponent(actionId)}/run`;
      return mapTerminal(await postJson<TerminalDto>(url(projectId, path), toPlaceDto(place)));
    },
  };
}
