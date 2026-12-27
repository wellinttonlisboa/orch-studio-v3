import type { AppQuit } from "@/application/ports/appQuit";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";

/** A browser tab closes by itself: the agents work somewhere else. */
export function createAppQuit(): AppQuit {
  return {
    onAsked(listener) {
      const desktop = readDesktopApi();
      if (!desktop) {
        return () => {};
      }
      let listening = true;
      void desktop.quitAsked().then((asked) => {
        if (asked && listening) {
          listener();
        }
      });
      const stop = desktop.onQuitAsked(listener);
      return () => {
        listening = false;
        stop();
      };
    },
    async answer(quit) {
      await readDesktopApi()?.answerQuit(quit);
    },
  };
}
