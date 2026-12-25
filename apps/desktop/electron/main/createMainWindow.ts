import path from "node:path";
import { fileURLToPath } from "node:url";
import { app, BrowserWindow } from "electron";
import { openHttpOrHttpsExternal } from "./safeExternalUrl.js";

const moduleDir = path.dirname(fileURLToPath(import.meta.url));

export type CreateMainWindowOptions = {
  apiBaseUrl: string;
};

export function createMainWindow(options: CreateMainWindowOptions): BrowserWindow {
  const preloadPath = path.join(moduleDir, "../preload/index.js");

  const window = new BrowserWindow({
    width: 1280,
    height: 800,
    minWidth: 960,
    minHeight: 640,
    show: false,
    ...(process.platform === "darwin" ? { titleBarStyle: "hiddenInset" as const } : {}),
    webPreferences: {
      preload: preloadPath,
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      additionalArguments: [
        `--orch-api-base-url=${options.apiBaseUrl}`,
        `--orch-app-version=${app.getVersion()}`,
      ],
    },
  });

  window.on("ready-to-show", () => {
    window.show();
  });

  window.on("enter-full-screen", () => {
    window.webContents.send("orch:fullscreen-changed", true);
  });
  window.on("leave-full-screen", () => {
    window.webContents.send("orch:fullscreen-changed", false);
  });
  window.on("maximize", () => {
    window.webContents.send("orch:maximized-changed", true);
  });
  window.on("unmaximize", () => {
    window.webContents.send("orch:maximized-changed", false);
  });

  window.webContents.setWindowOpenHandler(({ url }) => {
    void openHttpOrHttpsExternal(url).catch(() => {
      // Popups with blocked or invalid URLs are denied without surfacing to the renderer.
    });
    return { action: "deny" };
  });

  const devServerUrl = process.env.MAIN_WINDOW_VITE_DEV_SERVER_URL;
  if (devServerUrl) {
    void window.loadURL(devServerUrl);
  } else {
    const indexHtml = path.join(moduleDir, "../../dist/index.html");
    void window.loadFile(indexHtml);
  }

  return window;
}