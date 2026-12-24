import {
  type AppUpdateCheckResult,
  type AppUpdateGateway,
  AppUpdateNoPendingError,
} from "@/application/ports/appUpdateGateway";
import type { TransportKind } from "@/application/ports/systemGateway";

type UpdaterModule = typeof import("@tauri-apps/plugin-updater");
type PendingUpdate = Awaited<ReturnType<UpdaterModule["check"]>>;

function formatUpdaterError(error: unknown): Error {
  return error instanceof Error ? error : new Error(String(error));
}

export function createTauriAppUpdateGateway(
  kind: TransportKind,
  configured = false,
): AppUpdateGateway {
  let pendingUpdate: PendingUpdate | undefined;

  return {
    kind,
    isSupported: configured,
    async checkForUpdate(): Promise<AppUpdateCheckResult> {
      pendingUpdate = undefined;
      try {
        const { check } = await import("@tauri-apps/plugin-updater");
        const update = await check();
        if (!update) {
          return { available: false };
        }
        pendingUpdate = update;
        return {
          available: true,
          version: update.version,
          notes: update.body ?? null,
        };
      } catch (error) {
        throw formatUpdaterError(error);
      }
    },
    async downloadAndInstall(onProgress) {
      const update = pendingUpdate;
      if (!update) {
        throw new AppUpdateNoPendingError();
      }
      let downloaded = 0;
      let contentLength = 0;
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          contentLength = event.data.contentLength ?? 0;
          onProgress(0);
          return;
        }
        if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (contentLength > 0) {
            onProgress(Math.min(100, Math.round((downloaded / contentLength) * 100)));
          }
          return;
        }
        if (event.event === "Finished") {
          onProgress(100);
        }
      });
    },
    async relaunch() {
      const { relaunch } = await import("@tauri-apps/plugin-process");
      await relaunch();
    },
  };
}
