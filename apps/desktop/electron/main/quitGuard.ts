import { app, type BrowserWindow, ipcMain, powerMonitor } from "electron";
import type { SidecarHandle } from "./sidecarProcess.js";

const ANSWER_TIMEOUT_MS = 2_000;

type QuitGuardOptions = {
  sidecar: () => SidecarHandle | null;
  /** The window of the app, open again when the person had closed it. */
  window: () => BrowserWindow | null;
};

export type QuitGuard = {
  /** Whether the app may quit now. When it may not, the guard quits later if that is the case. */
  mayQuit: () => boolean;
  /** Quits without asking: the system or the terminal said so. */
  allow: () => void;
};

/** Asks before agents that work are stopped. The page of the app shows them and answers. */
export function createQuitGuard({ sidecar, window }: QuitGuardOptions): QuitGuard {
  let allowed = false;
  let looking = false;
  let asked = false;

  ipcMain.handle("code-studio:quit-asked", () => asked);
  ipcMain.handle("code-studio:answer-quit", (_event, quit: unknown) => {
    asked = false;
    if (quit === true) {
      allowed = true;
      app.quit();
    }
  });
  // A computer that turns off does not wait for an answer.
  powerMonitor.on("shutdown", () => {
    allowed = true;
  });

  const look = async (handle: SidecarHandle) => {
    if (!(await agentsWork(handle))) {
      allowed = true;
      app.quit();
      return;
    }
    const shown = window();
    if (shown === null) {
      return;
    }
    asked = true;
    if (shown.isMinimized()) {
      shown.restore();
    }
    shown.show();
    shown.focus();
    // A page that is still loading asks by itself.
    shown.webContents.send("code-studio:quit-asked");
  };

  return {
    mayQuit() {
      const handle = sidecar();
      if (allowed || handle === null) {
        return true;
      }
      if (!looking) {
        looking = true;
        void look(handle).finally(() => {
          looking = false;
        });
      }
      return false;
    },
    allow() {
      allowed = true;
    },
  };
}

/** A sidecar that does not answer has nobody to wait for. */
async function agentsWork({ baseUrl, sessionToken }: SidecarHandle): Promise<boolean> {
  try {
    const response = await fetch(new URL("/api/working-agents", baseUrl), {
      headers: { Authorization: `Bearer ${sessionToken}` },
      signal: AbortSignal.timeout(ANSWER_TIMEOUT_MS),
    });
    const agents: unknown = await response.json();
    return response.ok && Array.isArray(agents) && agents.length > 0;
  } catch {
    return false;
  }
}
