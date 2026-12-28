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
    async getWorkOverview() {
      return mapWorkOverview(await getJson<WorkOverviewDto>(apiUrl("/api/overview", baseUrl)));
    },
    async listEndedToday(limit) {
      const url = apiUrl(`/api/overview/ended?limit=${limit}`, baseUrl);
      return mapEndedToday(await getJson<EndedTodayDto>(url));
    },
  };
}
