import type { ExternalLinks } from "@/application/ports/externalLinks";
import { readOrchDesktopApi } from "@/infrastructure/desktop/orchDesktopApi";

/** Uses the desktop shell, or a new tab when the interface runs in a browser. */
export function createExternalLinks(): ExternalLinks {
  return {
    async open(url) {
      const desktop = readOrchDesktopApi();
      if (desktop) {
        await desktop.openExternal(url);
      } else {
        window.open(url, "_blank", "noopener,noreferrer");
      }
    },
  };
}
