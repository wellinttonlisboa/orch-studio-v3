import { create } from "zustand";
import { persist } from "zustand/middleware";
import { type ShellTab, sameShellTab } from "@/domain/ide/shellTab";

type ShellTabState = {
  tabs: ShellTab[];
  activeId: string | null;
  open: (tab: ShellTab) => void;
  close: (id: string) => ShellTab | null;
  activate: (id: string) => void;
};

const OVERVIEW: ShellTab = {
  id: "overview:/",
  kind: "overview",
  href: "/",
  cardId: null,
  path: null,
  initiativeId: null,
};

/** Open editor tabs, restored on the next launch. */
export const useShellTabStore = create<ShellTabState>()(
  persist(
    (set, get) => ({
      tabs: [OVERVIEW],
      activeId: OVERVIEW.id,
      open: (tab) => {
        const tabs = get().tabs;
        const current = tabs.find((own) => sameShellTab(own, tab));
        if (
          current &&
          get().activeId === tab.id &&
          current.href === tab.href &&
          current.kind === tab.kind &&
          current.cardId === tab.cardId &&
          current.path === tab.path &&
          current.initiativeId === tab.initiativeId
        ) {
          return;
        }
        const exists = Boolean(current);
        set({
          tabs: exists ? tabs.map((own) => (own.id === tab.id ? tab : own)) : [...tabs, tab],
          activeId: tab.id,
        });
      },
      close: (id) => {
        const tabs = get().tabs.filter((tab) => tab.id !== id);
        const next = tabs.length > 0 ? tabs : [OVERVIEW];
        const activeId = get().activeId === id ? (next.at(-1)?.id ?? OVERVIEW.id) : get().activeId;
        set({ tabs: next, activeId });
        return next.find((tab) => tab.id === activeId) ?? next.at(-1) ?? OVERVIEW;
      },
      activate: (activeId) => set({ activeId }),
    }),
    {
      name: "code-studio-shell-tabs",
      partialize: (state) => ({ tabs: state.tabs, activeId: state.activeId }),
    },
  ),
);
