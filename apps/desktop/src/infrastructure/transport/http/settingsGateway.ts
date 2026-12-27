import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  AppSettingsDto,
  ConversationDefaultsDto,
  ProjectOverridesDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapAppSettings,
  mapConversationDefaults,
  mapProjectOverrides,
  toAppSettingsDto,
  toConversationChoicesDto,
} from "@/infrastructure/transport/mappers/settingsMapper";

export function createHttpSettingsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SettingsGateway {
  const conversations = (projectId: string | null) => {
    const level = projectId === null ? "" : `?project_id=${encodeURIComponent(projectId)}`;
    return apiUrl(`/api/conversation-defaults${level}`, baseUrl);
  };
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
    async getConversationDefaults(projectId) {
      const dto = await getJson<ConversationDefaultsDto>(conversations(projectId));
      return mapConversationDefaults(dto);
    },
    async saveConversationDefaults(projectId, choices) {
      const dto = await putJson<ConversationDefaultsDto>(
        conversations(projectId),
        toConversationChoicesDto(choices),
      );
      return mapConversationDefaults(dto);
    },
    async listProjectOverrides() {
      const url = apiUrl("/api/settings/project-overrides", baseUrl);
      return (await getJson<ProjectOverridesDto[]>(url)).map(mapProjectOverrides);
    },
  };
}
