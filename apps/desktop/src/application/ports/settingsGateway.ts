import type { TransportKind } from "@/application/ports/systemGateway";
import type { AppSettings, ProjectAgentDefaults } from "@/domain/settings/appSettings";

/** Port for app and project agent settings. */
export interface SettingsGateway {
  readonly kind: TransportKind;
  getAppSettings(): Promise<AppSettings>;
  updateAppSettings(settings: AppSettings): Promise<AppSettings>;
  getProjectAgentDefaults(projectId: string): Promise<ProjectAgentDefaults>;
  updateProjectAgentDefaults(
    projectId: string,
    defaults: ProjectAgentDefaults,
  ): Promise<ProjectAgentDefaults>;
}
