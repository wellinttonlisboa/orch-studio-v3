import type {
  LabelGroupsGateway,
  UpsertLabelGroupInput,
} from "@/application/ports/labelGroupsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { LabelGroupDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapLabelGroup } from "@/infrastructure/transport/mappers/labelGroupMapper";

function labelGroupsPath(baseUrl: string, suffix = ""): string {
  return apiUrl(`/api/v3/label-groups${suffix}`, baseUrl);
}

export function createHttpLabelGroupsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): LabelGroupsGateway {
  return {
    kind,
    async listLabelGroups(projectId) {
      const query =
        projectId !== undefined && projectId !== null
          ? `?project_id=${encodeURIComponent(projectId)}`
          : "";
      const dto = await getJson<LabelGroupDto[]>(`${labelGroupsPath(baseUrl)}${query}`);
      return dto.map(mapLabelGroup);
    },
    async upsertLabelGroup(input: UpsertLabelGroupInput) {
      const dto = await putJson<LabelGroupDto>(labelGroupsPath(baseUrl), {
        id: input.id,
        name: input.name,
        project_id: input.projectId,
        ordinal: input.ordinal,
        labels: input.labels.map((label) => ({
          id: label.id,
          name: label.name,
          swatch: label.swatch,
        })),
      });
      return mapLabelGroup(dto);
    },
    async deleteLabelGroup(id, projectId) {
      const query =
        projectId !== undefined && projectId !== null
          ? `?project_id=${encodeURIComponent(projectId)}`
          : "";
      await deleteJson(`${labelGroupsPath(baseUrl, `/${encodeURIComponent(id)}`)}${query}`);
    },
  };
}
