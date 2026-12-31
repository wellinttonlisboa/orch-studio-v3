import { create } from "zustand";
import { persist } from "zustand/middleware";
import {
  canShellHistoryBack,
  canShellHistoryForward,
  emptyShellHistory,
  pushShellHistory,
  type ShellHistory,
  shellHistoryBack,
  shellHistoryForward,
} from "@/domain/navigation/shellHistory";
import {
  hrefAfterClosingTopPanel,
  openStackedPanelCount,
  type ShellPanel,
  shellPanelsFromLocation,
} from "@/domain/navigation/shellPanel";

type ShellNavState = {
  panels: ShellPanel[];
  history: ShellHistory;
  skipHistory: boolean;
  applyLocation: (pathname: string, search: Record<string, unknown>) => void;
  closeTopPanel: () => string;
  goBack: () => string | null;
  goForward: () => string | null;
  openCount: () => number;
  canBack: () => boolean;
  canForward: () => boolean;
};

/** Stacked panels and navigation history, restored on the next launch. */
export const useShellNavStore = create<ShellNavState>()(
  persist(
    (set, get) => ({
      panels: shellPanelsFromLocation({ pathname: "/", search: {} }),
      history: emptyShellHistory(),
      skipHistory: false,
      applyLocation: (pathname, search) => {
        const panels = shellPanelsFromLocation({ pathname, search });
        const href = panels[panels.length - 1]?.href ?? "/";
        const skip = get().skipHistory;
        set({
          panels,
          skipHistory: false,
          history: skip ? get().history : pushShellHistory(get().history, href),
        });
      },
      closeTopPanel: () => hrefAfterClosingTopPanel(get().panels),
      goBack: () => {
        const moved = shellHistoryBack(get().history);
        if (!moved) {
          return null;
        }
        set({ history: moved.history, skipHistory: true });
        return moved.href;
      },
      goForward: () => {
        const moved = shellHistoryForward(get().history);
        if (!moved) {
          return null;
        }
        set({ history: moved.history, skipHistory: true });
        return moved.href;
      },
      openCount: () => openStackedPanelCount(get().panels),
      canBack: () => canShellHistoryBack(get().history),
      canForward: () => canShellHistoryForward(get().history),
    }),
    {
      name: "code-studio-shell-nav",
      partialize: (state) => ({ panels: state.panels, history: state.history }),
    },
  ),
);
