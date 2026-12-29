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
  const fromEnv = process.env.CODE_STUDIO_API_BASE_URL;
  if (fromEnv !== undefined && fromEnv.length > 0) {
    return fromEnv;
  }
  const fromArgv = readFlagValue("--code-studio-api-base-url");
  if (fromArgv !== undefined && fromArgv.length > 0) {
    return fromArgv;
  }
  throw new Error("Code Studio desktop API base URL was not injected by the main process");
}

const desktopApi = {
  apiBaseUrl: readApiBaseUrl(),
  platform: process.platform,
  appVersion: readFlagValue("--code-studio-app-version") ?? "0.0.0",
  pickDirectory: (): Promise<string | null> => ipcRenderer.invoke("code-studio:pick-directory"),
  openExternal: (url: string): Promise<void> => ipcRenderer.invoke("code-studio:open-external", url),
  openProjectConfig: (projectPath: string): Promise<void> =>
    ipcRenderer.invoke("code-studio:open-project-config", projectPath),
  tellPerson: (notice: { id: string; title: string; text: string }): Promise<void> =>
    ipcRenderer.invoke("code-studio:tell-person", notice),
  onNoticeOpened: (callback: (id: string) => void): (() => void) => {
    const listener = (_event: Electron.IpcRendererEvent, id: string) => {
      callback(id);
    };
    ipcRenderer.on("code-studio:notice-opened", listener);
    return () => {
      ipcRenderer.removeListener("code-studio:notice-opened", listener);
    };
  },
  quitAsked: (): Promise<boolean> => ipcRenderer.invoke("code-studio:quit-asked"),
  onQuitAsked: (callback: () => void): (() => void) => {
    const listener = () => {
      callback();
    };
    ipcRenderer.on("code-studio:quit-asked", listener);
    return () => {
      ipcRenderer.removeListener("code-studio:quit-asked", listener);
    };
  },
  answerQuit: (quit: boolean): Promise<void> => ipcRenderer.invoke("code-studio:answer-quit", quit),
  isFullscreen: (): Promise<boolean> => ipcRenderer.invoke("code-studio:is-fullscreen"),
  isMaximized: (): Promise<boolean> => ipcRenderer.invoke("code-studio:is-maximized"),
  onFullscreenChanged: (callback: (fullscreen: boolean) => void): (() => void) => {
    const listener = (_event: Electron.IpcRendererEvent, fullscreen: boolean) => {
      callback(fullscreen);
    };
    ipcRenderer.on("code-studio:fullscreen-changed", listener);
    return () => {
      ipcRenderer.removeListener("code-studio:fullscreen-changed", listener);
    };
  },
  onMaximizedChanged: (callback: (maximized: boolean) => void): (() => void) => {
    const listener = (_event: Electron.IpcRendererEvent, maximized: boolean) => {
      callback(maximized);
    };
    ipcRenderer.on("code-studio:maximized-changed", listener);
    return () => {
      ipcRenderer.removeListener("code-studio:maximized-changed", listener);
    };
  },
} as const;

contextBridge.exposeInMainWorld("codeStudio", desktopApi);