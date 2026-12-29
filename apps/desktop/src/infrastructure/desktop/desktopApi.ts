export type DesktopApi = {
  readonly apiBaseUrl: string;
  readonly platform: NodeJS.Platform;
  readonly appVersion: string;
  pickDirectory(): Promise<string | null>;
  openExternal(url: string): Promise<void>;
  /** Opens the file of a project in the editor of the system. */
  openProjectConfig(projectPath: string): Promise<void>;
  tellPerson(notice: { id: string; title: string; text: string }): Promise<void>;
  onNoticeOpened(callback: (id: string) => void): () => void;
  /** Whether the person asked to quit and waits for the page. */
  quitAsked(): Promise<boolean>;
  onQuitAsked(callback: () => void): () => void;
  answerQuit(quit: boolean): Promise<void>;
  isFullscreen(): Promise<boolean>;
  isMaximized(): Promise<boolean>;
  onFullscreenChanged?(callback: (fullscreen: boolean) => void): () => void;
  onMaximizedChanged?(callback: (maximized: boolean) => void): () => void;
};

declare global {
  interface Window {
    codeStudio?: DesktopApi;
  }
}

export function readDesktopApi(): DesktopApi | undefined {
  if (typeof window === "undefined") {
    return undefined;
  }
  return window.codeStudio;
}
