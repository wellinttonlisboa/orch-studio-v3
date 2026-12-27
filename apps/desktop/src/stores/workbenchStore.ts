import { create } from "zustand";
import { persist } from "zustand/middleware";

/** A tab of the panel at the bottom: a terminal, or a view of the page that is open. */
export type BottomTab = { type: "terminal"; id: string } | { type: "page"; id: string };

/** Screens with a panel at the right. Each one keeps its own tabs. */
export type SideScreen = "card" | "conversation";

export type SideState = {
  open: boolean;
  /** Tabs that the person added. */
  added: string[];
  active: string | null;
};

const SIDE: SideState = { open: true, added: [], active: null };

interface WorkbenchState {
  bottomOpen: boolean;
  bottomHeight: number;
  bottomTab: BottomTab | null;
  /** The panel at the bottom takes the place of the page. */
  bottomFull: boolean;
  /** Two terminals side by side. */
  split: readonly [string, string] | null;
  side: Record<SideScreen, SideState>;
  sideWidth: number;
  setBottomOpen: (open: boolean) => void;
  setBottomHeight: (height: number) => void;
  setBottomFull: (full: boolean) => void;
  /** Shows a tab, and the panel with it. */
  showBottom: (tab: BottomTab) => void;
  setSplit: (split: readonly [string, string] | null) => void;
  setSide: (screen: SideScreen, change: Partial<SideState>) => void;
  setSideWidth: (width: number) => void;
}

/** How the person arranged the panels around the page. */
export const useWorkbenchStore = create<WorkbenchState>()(
  persist(
    (set) => ({
      // Where there is nothing to show, it does not take any room.
      bottomOpen: true,
      bottomHeight: 260,
      bottomTab: null,
      bottomFull: false,
      split: null,
      side: { card: SIDE, conversation: SIDE },
      sideWidth: 320,
      setBottomOpen: (bottomOpen) =>
        set(bottomOpen ? { bottomOpen } : { bottomOpen, bottomFull: false }),
      setBottomHeight: (bottomHeight) => set({ bottomHeight }),
      setBottomFull: (bottomFull) => set({ bottomFull }),
      showBottom: (bottomTab) => set({ bottomTab, bottomOpen: true }),
      setSplit: (split) => set({ split }),
      setSide: (screen, change) =>
        set(({ side }) => ({ side: { ...side, [screen]: { ...side[screen], ...change } } })),
      setSideWidth: (sideWidth) => set({ sideWidth }),
    }),
    {
      name: "code-studio-workbench",
      // Terminals do not outlive the app.
      partialize: ({ bottomOpen, bottomHeight, side, sideWidth }) => ({
        bottomOpen,
        bottomHeight,
        side,
        sideWidth,
      }),
    },
  ),
);
