import type { AppUpdateCheckResult, AppUpdateGateway } from "@/application/ports/appUpdateGateway";
import type { TransportKind } from "@/application/ports/systemGateway";

export function createHttpAppUpdateGateway(kind: TransportKind): AppUpdateGateway {
  return {
    kind,
    isSupported: false,
    async checkForUpdate(): Promise<AppUpdateCheckResult> {
      return { available: false };
    },
    async downloadAndInstall() {},
    async relaunch() {},
  };
}
