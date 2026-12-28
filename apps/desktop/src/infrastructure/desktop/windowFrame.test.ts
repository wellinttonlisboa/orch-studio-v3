import { afterEach, describe, expect, it, vi } from "vitest";
import type { DesktopApi } from "@/infrastructure/desktop/desktopApi";
import { createWindowFrame } from "@/infrastructure/desktop/windowFrame";

function desktop(platform: NodeJS.Platform, fullscreen: boolean) {
  let changed: (fullscreen: boolean) => void = () => {};
  window.codeStudio = {
    platform,
    isFullscreen: () => Promise.resolve(fullscreen),
    onFullscreenChanged: (callback: (fullscreen: boolean) => void) => {
      changed = callback;
      return () => {};
    },
  } as unknown as DesktopApi;
  return (value: boolean) => changed(value);
}

describe("createWindowFrame", () => {
  afterEach(() => {
    delete window.codeStudio;
  });

  it("keeps the place of the buttons on macOS and gives it back in full screen", async () => {
    const change = desktop("darwin", false);
    const heard = vi.fn();
    createWindowFrame().onButtonsOverPage(heard);
    await Promise.resolve();
    expect(heard).toHaveBeenLastCalledWith(true);
    change(true);
    expect(heard).toHaveBeenLastCalledWith(false);
    change(false);
    expect(heard).toHaveBeenLastCalledWith(true);
  });

  it("knows when the window already opens in full screen", async () => {
    desktop("darwin", true);
    const heard = vi.fn();
    createWindowFrame().onButtonsOverPage(heard);
    await Promise.resolve();
    expect(heard).toHaveBeenLastCalledWith(false);
  });

  it("says nothing on the other systems and in the browser", () => {
    desktop("win32", false);
    const heard = vi.fn();
    createWindowFrame().onButtonsOverPage(heard);
    delete window.codeStudio;
    createWindowFrame().onButtonsOverPage(heard);
    expect(heard).not.toHaveBeenCalled();
  });
});
