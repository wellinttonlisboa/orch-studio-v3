import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { AppSettingsDto, ProjectAgentDefaultsDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAppSettings,
  mapProjectAgentDefaults,
  toAppSettingsDto,
  toProjectAgentDefaultsDto,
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
    async getProjectAgentDefaults(projectId) {
      const dto = await getJson<ProjectAgentDefaultsDto>(
        apiUrl(`/api/projects/${encodeURIComponent(projectId)}/settings/agents`, baseUrl),
      );
      return mapProjectAgentDefaults(dto);
    },
    async updateProjectAgentDefaults(projectId, defaults) {
      const path = apiUrl(
        `/api/projects/${encodeURIComponent(projectId)}/settings/agents`,
        baseUrl,
      );
      const dto = await putJson<ProjectAgentDefaultsDto>(path, toProjectAgentDefaultsDto(defaults));
      return mapProjectAgentDefaults(dto);
    },
  };
}
