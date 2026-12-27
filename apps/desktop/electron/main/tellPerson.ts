import { type BrowserWindow, Notification } from "electron";

/** Kept until they close: a notice that nobody holds does not hear the click. */
const shown = new Map<string, Notification>();

function textOf(notice: unknown, name: string): string {
  const value = (notice as Record<string, unknown> | null)?.[name];
  return typeof value === "string" ? value.slice(0, 300) : "";
}

/** Shows a notice of the system. A click brings the window back and tells it which one it was. */
export function tellPerson(window: BrowserWindow, notice: unknown): void {
  const [id, title, body] = [textOf(notice, "id"), textOf(notice, "title"), textOf(notice, "text")];
  if (id === "" || title === "" || !Notification.isSupported()) {
    return;
  }
  const own = new Notification({ title, body });
  own.on("click", () => {
    shown.delete(id);
    if (window.isDestroyed()) {
      return;
    }
    if (window.isMinimized()) {
      window.restore();
    }
    window.show();
    window.focus();
    window.webContents.send("code-studio:notice-opened", id);
  });
  own.on("close", () => shown.delete(id));
  shown.get(id)?.close();
  shown.set(id, own);
  own.show();
}
