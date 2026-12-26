import type { SupportBundleGateway } from "@/application/ports/supportBundleGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SupportBundleDto } from "@/infrastructure/generated/bindings";
import { mapSupportBundle } from "@/infrastructure/transport/mappers/supportBundleMapper";
import { apiUrl, getJson, resolveApiBaseUrl } from "./client";

export function createHttpSupportBundleGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SupportBundleGateway {
  return {
    kind,
    async fetchSupportBundle() {
      const dto = await getJson<SupportBundleDto>(apiUrl("/api/v3/support-bundle", baseUrl));
      return mapSupportBundle(dto);
    },
  };
}
