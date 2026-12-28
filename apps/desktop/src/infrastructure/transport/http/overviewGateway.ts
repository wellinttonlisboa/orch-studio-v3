import type { OverviewGateway } from "@/application/ports/overviewGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { WorkOverviewDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapWorkOverview } from "@/infrastructure/transport/mappers/overviewMapper";

export function createHttpOverviewGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): OverviewGateway {
  return {
    kind,
    async getWorkOverview() {
      return mapWorkOverview(await getJson<WorkOverviewDto>(apiUrl("/api/overview", baseUrl)));
    },
  };
}
