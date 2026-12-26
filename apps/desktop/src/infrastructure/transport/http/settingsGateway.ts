import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AppSettingsDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAppSettings,
  toAppSettingsDto,
} from "@/infrastructure/transport/mappers/settingsMapper";

export function createHttpSettingsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SettingsGateway {
  return {
    kind,
    async getAppSettings() {
      const dto = await getJson<AppSettingsDto>(apiUrl("/api/settings", baseUrl));
      return mapAppSettings(dto);
    },
    async updateAppSettings(settings) {
      const dto = await putJson<AppSettingsDto>(
        apiUrl("/api/settings", baseUrl),
        toAppSettingsDto(settings),
      );
      return mapAppSettings(dto);
    },
  };
}
