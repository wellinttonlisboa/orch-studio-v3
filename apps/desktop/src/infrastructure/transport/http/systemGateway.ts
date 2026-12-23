import type { SystemGateway, TransportKind } from "@/application/ports/systemGateway";
import type { SystemHealthDto } from "@/infrastructure/generated/bindings";
import { apiUrl, getJson, resolveApiBaseUrl } from "@/infrastructure/transport/http/client";
import { mapSystemHealth } from "@/infrastructure/transport/mappers/systemMapper";

export function createHttpSystemGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SystemGateway {
  return {
    kind,
    async getSystemHealth() {
      const dto = await getJson<SystemHealthDto>(apiUrl("/api/health", baseUrl));
      return mapSystemHealth(dto);
    },
  };
}
