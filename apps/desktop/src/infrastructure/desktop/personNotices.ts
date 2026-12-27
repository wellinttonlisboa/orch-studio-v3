import type { PersonNotices } from "@/application/ports/personNotices";
import { readDesktopApi } from "@/infrastructure/desktop/desktopApi";

/** Uses the notices of the system. In a browser there are none: the page asks for nothing. */
export function createPersonNotices(): PersonNotices {
  return {
    isWatching: () => document.hasFocus(),
    async tell(notice) {
      await readDesktopApi()?.tellPerson(notice);
    },
    onOpened: (listener) => readDesktopApi()?.onNoticeOpened(listener) ?? (() => {}),
  };
}
