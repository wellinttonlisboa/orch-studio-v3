import type { TransportKind } from "@/application/ports/systemGateway";

/** Result when no newer build is published. */
export type AppUpdateNotAvailable = { available: false };

/** Result when the updater finds a newer signed build. */
export type AppUpdateAvailable = {
  available: true;
  version: string;
  notes: string | null;
};

export type AppUpdateCheckResult = AppUpdateNotAvailable | AppUpdateAvailable;

/** Port for desktop auto-update (Tauri updater plugin). */
export interface AppUpdateGateway {
  readonly kind: TransportKind;
  /** False in browser HTTP mode or when the updater is not configured. */
  readonly isSupported: boolean;
  checkForUpdate(): Promise<AppUpdateCheckResult>;
  downloadAndInstall(onProgress: (percent: number) => void): Promise<void>;
  relaunch(): Promise<void>;
}
