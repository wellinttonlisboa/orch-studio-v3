import path from "node:path";
import { fileURLToPath } from "node:url";
import { app, BrowserWindow } from "electron";
import { isRendererPage } from "./rendererOrigin.js";
import { openHttpOrHttpsExternal } from "./safeExternalUrl.js";

const moduleDir = path.dirname(fileURLToPath(import.meta.url));

export type CreateMainWindowOptions = {
  apiBaseUrl: string;
  rendererUrl: string;
};

export function createMainWindow(options: CreateMainWindowOptions): BrowserWindow {
  const preloadPath = path.join(moduleDir, "../preload/index.js");

  const window = new BrowserWindow({
    width: 1280,
    height: 800,
    minWidth: 960,
    minHeight: 640,
    show: false,
    ...(process.platform === "darwin"
      ? { titleBarStyle: "hiddenInset" as const, trafficLightPosition: { x: 14, y: 12 } }
      : {}),
    webPreferences: {
      preload: preloadPath,
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      additionalArguments: [
        `--code-studio-api-base-url=${options.apiBaseUrl}`,
        `--code-studio-app-version=${app.getVersion()}`,
      ],
    },
  });

  window.on("ready-to-show", () => {
    window.show();
  });

  window.on("enter-full-screen", () => {
    window.webContents.send("code-studio:fullscreen-changed", true);
  });
  window.on("leave-full-screen", () => {
    window.webContents.send("code-studio:fullscreen-changed", false);
  });
  window.on("maximize", () => {
    window.webContents.send("code-studio:maximized-changed", true);
  });
  window.on("unmaximize", () => {
    window.webContents.send("code-studio:maximized-changed", false);
  });

  window.webContents.setWindowOpenHandler(({ url }) => {
    void openHttpOrHttpsExternal(url).catch(() => {
      // Popups with blocked or invalid URLs are denied without surfacing to the renderer.
    });
    return { action: "deny" };
  });

  window.webContents.on("will-navigate", (event) => {
    if (!isRendererPage(options.rendererUrl, event.url)) {
      event.preventDefault();
    }
  });

  void window.loadURL(options.rendererUrl);

  return window;
}