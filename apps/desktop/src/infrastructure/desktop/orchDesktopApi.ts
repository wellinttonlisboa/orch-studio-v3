export type OrchDesktopApi = {
  readonly apiBaseUrl: string;
  readonly platform: NodeJS.Platform;
  readonly appVersion: string;
  pickDirectory(): Promise<string | null>;
  openExternal(url: string): Promise<void>;
  isFullscreen(): Promise<boolean>;
  isMaximized(): Promise<boolean>;
  onFullscreenChanged?(callback: (fullscreen: boolean) => void): () => void;
  onMaximizedChanged?(callback: (maximized: boolean) => void): () => void;
};

declare global {
  interface Window {
    orchDesktop?: OrchDesktopApi;
  }
}

export function readOrchDesktopApi(): OrchDesktopApi | undefined {
  if (typeof window === "undefined") {
    return undefined;
  }
  return window.orchDesktop;
}
