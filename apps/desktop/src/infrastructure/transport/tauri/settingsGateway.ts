import type { SettingsGateway } from "@/application/ports/settingsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import {
  mapAppSettings,
  mapProjectAgentDefaults,
  toAppSettingsDto,
  toProjectAgentDefaultsDto,
} from "@/infrastructure/transport/mappers/settingsMapper";

export function createTauriSettingsGateway(kind: TransportKind): SettingsGateway {
  return {
    kind,
    async getAppSettings() {
      const dto = await commands.getAppSettings();
      return mapAppSettings(dto);
    },
    async updateAppSettings(settings) {
      const dto = await commands.updateAppSettings(toAppSettingsDto(settings));
      return mapAppSettings(dto);
    },
    async getProjectAgentDefaults(projectId) {
      const dto = await commands.getProjectAgentDefaults(projectId);
      return mapProjectAgentDefaults(dto);
    },
    async updateProjectAgentDefaults(projectId, defaults) {
      const dto = await commands.updateProjectAgentDefaults(
        projectId,
        toProjectAgentDefaultsDto(defaults),
      );
      return mapProjectAgentDefaults(dto);
    },
  };
}
