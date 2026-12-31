import type { ProjectWorkspaceGateway } from "@/application/ports/projectWorkspaceGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorkspaceDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  postJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapProjectWorkspace } from "@/infrastructure/transport/mappers/projectWorkspaceMapper";

export function createHttpProjectWorkspaceGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectWorkspaceGateway {
  return {
    kind,
    async listWorkspaces() {
      const dto = await getJson<WorkspaceDto[]>(apiUrl("/api/project-workspaces", baseUrl));
      return dto.map(mapProjectWorkspace);
    },
    async createWorkspace(input) {
      const dto = await postJson<WorkspaceDto>(apiUrl("/api/project-workspaces", baseUrl), {
        name: input.name,
        id: input.id ?? "",
        project_ids: input.projectIds,
      });
      return mapProjectWorkspace(dto);
    },
    async showWorkspace(id) {
      const dto = await getJson<WorkspaceDto>(
        apiUrl(`/api/project-workspaces/${encodeURIComponent(id)}`, baseUrl),
      );
      return mapProjectWorkspace(dto);
    },
    async updateWorkspace(id, input) {
      const dto = await putJson<WorkspaceDto>(
        apiUrl(`/api/project-workspaces/${encodeURIComponent(id)}`, baseUrl),
        {
          name: input.name ?? "",
          project_ids: input.projectIds,
        },
      );
      return mapProjectWorkspace(dto);
    },
  };
}
