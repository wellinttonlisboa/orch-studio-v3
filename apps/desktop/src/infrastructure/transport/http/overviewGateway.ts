import type { OverviewGateway } from "@/application/ports/overviewGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { EndedTodayDto, WorkOverviewDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapEndedToday, mapWorkOverview } from "@/infrastructure/transport/mappers/overviewMapper";

export function createHttpOverviewGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): OverviewGateway {
  return {
    kind,
    async getWorkOverview(projectId) {
      const query = projectId ? `?project_id=${encodeURIComponent(projectId)}` : "";
      return mapWorkOverview(
        await getJson<WorkOverviewDto>(apiUrl(`/api/overview${query}`, baseUrl)),
      );
    },
    async listEndedToday(limit, projectId) {
      const params = new URLSearchParams({ limit: String(limit) });
      if (projectId) {
        params.set("project_id", projectId);
      }
      const url = apiUrl(`/api/overview/ended?${params}`, baseUrl);
      return mapEndedToday(await getJson<EndedTodayDto>(url));
    },
  };
}
