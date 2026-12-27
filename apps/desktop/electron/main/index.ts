import {
  app,
  BrowserWindow,
  dialog,
  ipcMain,
  type IpcMainInvokeEvent,
  session,
} from "electron";
import { authorizeApiRequests } from "./authorizeApiRequests.js";
import { createMainWindow } from "./createMainWindow.js";
import { rendererOrigin, resolveRendererUrl } from "./rendererOrigin.js";
import { openHttpOrHttpsExternal } from "./safeExternalUrl.js";
import { shellTexts } from "./shellTexts.js";
import { startSidecar, type SidecarHandle } from "./sidecarProcess.js";
import { tellPerson } from "./tellPerson.js";

let mainWindow: BrowserWindow | null = null;
let sidecar: SidecarHandle | null = null;
let isQuitting = false;
const rendererUrl = resolveRendererUrl();

const gotSingleInstanceLock = app.requestSingleInstanceLock();
if (!gotSingleInstanceLock) {
  app.quit();
} else {
  app.on("second-instance", () => {
    if (mainWindow === null) {
      return;
    }
    if (mainWindow.isMinimized()) {
      mainWindow.restore();
    }
    mainWindow.focus();
  });
}

function windowFromEvent(event: IpcMainInvokeEvent): BrowserWindow | null {
  return BrowserWindow.fromWebContents(event.sender);
}

function registerIpcHandlers(): void {
  ipcMain.handle("code-studio:pick-directory", async (event) => {
    const parent = windowFromEvent(event) ?? mainWindow;
    const result = parent
      ? await dialog.showOpenDialog(parent, {
          properties: ["openDirectory", "createDirectory"],
        })
      : await dialog.showOpenDialog({
          properties: ["openDirectory", "createDirectory"],
        });
    if (result.canceled || result.filePaths.length === 0) {
      return null;
    }
    return result.filePaths[0] ?? null;
  });

  ipcMain.handle("code-studio:open-external", async (_event, url: unknown) => {
    if (typeof url !== "string" || url.length === 0) {
      throw new TypeError("openExternal requires a non-empty URL string");
    }
    await openHttpOrHttpsExternal(url);
  });

  ipcMain.handle("code-studio:tell-person", (event, notice: unknown) => {
    const window = windowFromEvent(event);
    if (window !== null) {
      tellPerson(window, notice);
    }
  });

  ipcMain.handle("code-studio:is-fullscreen", (event) => {
    return windowFromEvent(event)?.isFullScreen() ?? false;
  });

  ipcMain.handle("code-studio:is-maximized", (event) => {
    return windowFromEvent(event)?.isMaximized() ?? false;
  });
}

async function startApplication(): Promise<void> {
  registerIpcHandlers();
  sidecar = await startSidecar(rendererOrigin(rendererUrl));
  authorizeApiRequests(session.defaultSession, {
    apiBaseUrl: sidecar.baseUrl,
    sessionToken: sidecar.sessionToken,
    rendererUrl,
  });
  process.env.CODE_STUDIO_API_BASE_URL = sidecar.baseUrl;

  mainWindow = createMainWindow({ apiBaseUrl: sidecar.baseUrl, rendererUrl });
  mainWindow.on("closed", () => {
    mainWindow = null;
  });
}

function requestGracefulQuit(): void {
  app.quit();
}

if (gotSingleInstanceLock) {
  process.on("SIGINT", requestGracefulQuit);
  process.on("SIGTERM", requestGracefulQuit);

  void app
    .whenReady()
    .then(startApplication)
    .catch((error: unknown) => {
      console.error("Failed to start Code Studio desktop shell:", error);
      const texts = shellTexts(app.getLocale());
      const detail = error instanceof Error ? error.message : String(error);
      dialog.showErrorBox(texts["start_failed.title"], `${texts["start_failed.text"]}\n\n${detail}`);
      app.quit();
    });

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0 && sidecar !== null) {
      mainWindow = createMainWindow({ apiBaseUrl: sidecar.baseUrl, rendererUrl });
    }
  });

  app.on("window-all-closed", () => {
    if (process.platform !== "darwin") {
      app.quit();
    }
  });

  app.on("before-quit", (event) => {
    if (isQuitting || sidecar === null) {
      return;
    }
    event.preventDefault();
    isQuitting = true;
    const stop = sidecar.stop;
    sidecar = null;
    void stop()
      .catch((error: unknown) => {
        console.error("Failed to stop cs sidecar cleanly:", error);
      })
      .finally(() => {
        app.quit();
      });
  });
}