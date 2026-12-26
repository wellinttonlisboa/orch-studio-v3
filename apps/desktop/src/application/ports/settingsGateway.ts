import type { TransportKind } from "@/application/ports/systemGateway";
import type { AppSettings } from "@/domain/settings/appSettings";

/** Port for app and project agent settings. */
export interface SettingsGateway {
  readonly kind: TransportKind;
  getAppSettings(): Promise<AppSettings>;
  updateAppSettings(settings: AppSettings): Promise<AppSettings>;
}
