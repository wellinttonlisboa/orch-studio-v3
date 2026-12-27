import type { ExternalLinks } from "@/application/ports/externalLinks";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";

/** Uses the desktop shell, or a new tab when the interface runs in a browser. */
export function createExternalLinks(): ExternalLinks {
  return {
    async open(url) {
      const desktop = readDesktopApi();
      if (desktop) {
        await desktop.openExternal(url);
      } else {
        window.open(url, "_blank", "noopener,noreferrer");
      }
    },
  };
}
