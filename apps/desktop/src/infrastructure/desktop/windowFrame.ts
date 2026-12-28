import type { WindowFrame } from "@/application/ports/windowFrame";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";

/** macOS draws the buttons over the page, except in full screen, where they hide. */
export function createWindowFrame(): WindowFrame {
  return {
    onButtonsOverPage(listener) {
      const desktop = readDesktopApi();
      if (desktop?.platform !== "darwin") {
        return () => {};
      }
      let listening = true;
      let changed = false;
      listener(true);
      const stop = desktop.onFullscreenChanged?.((fullscreen) => {
        changed = true;
        listener(!fullscreen);
      });
      void desktop.isFullscreen().then((fullscreen) => {
        if (listening && !changed) {
          listener(!fullscreen);
        }
      });
      return () => {
        listening = false;
        stop?.();
      };
    },
  };
}
