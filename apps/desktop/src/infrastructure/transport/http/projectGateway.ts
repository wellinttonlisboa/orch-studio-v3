import type { ProjectGateway } from "@/application/ports/projectGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapProject } from "@/infrastructure/transport/mappers";

export function createHttpProjectGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): ProjectGateway {
  return {
    kind,
    async listProjects() {
      const projects = await getJson<ProjectDto[]>(apiUrl("/api/projects", baseUrl));
      return projects.map(mapProject);
    },
  };
}
