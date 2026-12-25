import { contextBridge, ipcRenderer } from "electron";

function readFlagValue(flag: string): string | undefined {
  const prefix = `${flag}=`;
  const match = process.argv.find((arg) => arg.startsWith(prefix));
  if (match === undefined) {
    return undefined;
  }
  return match.slice(prefix.length);
}

function readApiBaseUrl(): string {
  const fromEnv = process.env.ORCH_API_BASE_URL;
  if (fromEnv !== undefined && fromEnv.length > 0) {
    return fromEnv;
  }
  const fromArgv = readFlagValue("--orch-api-base-url");
  if (fromArgv !== undefined && fromArgv.length > 0) {
    return fromArgv;
  }
  throw new Error("Orch desktop API base URL was not injected by the main process");
}

const orchDesktopApi = {
  apiBaseUrl: readApiBaseUrl(),
  platform: process.platform,
  appVersion: readFlagValue("--orch-app-version") ?? "0.0.0",
  pickDirectory: (): Promise<string | null> => ipcRenderer.invoke("orch:pick-directory"),
  openExternal: (url: string): Promise<void> => ipcRenderer.invoke("orch:open-external", url),
  isFullscreen: (): Promise<boolean> => ipcRenderer.invoke("orch:is-fullscreen"),
  isMaximized: (): Promise<boolean> => ipcRenderer.invoke("orch:is-maximized"),
  onFullscreenChanged: (callback: (fullscreen: boolean) => void): (() => void) => {
    const listener = (_event: Electron.IpcRendererEvent, fullscreen: boolean) => {
      callback(fullscreen);
    };
    ipcRenderer.on("orch:fullscreen-changed", listener);
    return () => {
      ipcRenderer.removeListener("orch:fullscreen-changed", listener);
    };
  },
  onMaximizedChanged: (callback: (maximized: boolean) => void): (() => void) => {
    const listener = (_event: Electron.IpcRendererEvent, maximized: boolean) => {
      callback(maximized);
    };
    ipcRenderer.on("orch:maximized-changed", listener);
    return () => {
      ipcRenderer.removeListener("orch:maximized-changed", listener);
    };
  },
} as const;

contextBridge.exposeInMainWorld("orchDesktop", orchDesktopApi);