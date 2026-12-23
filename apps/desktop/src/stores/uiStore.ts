import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { SupportedLocale } from "@/i18n";

export type ThemeMode = "light" | "dark";

interface UiState {
  theme: ThemeMode;
  locale: SupportedLocale;
  navCollapsed: boolean;
  activeProjectId: string | null;
  setTheme: (theme: ThemeMode) => void;
  toggleTheme: () => void;
  setLocale: (locale: SupportedLocale) => void;
  setNavCollapsed: (collapsed: boolean) => void;
  setActiveProjectId: (projectId: string | null) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set, get) => ({
      theme: "dark",
      locale: "en",
      navCollapsed: false,
      activeProjectId: null,
      setTheme: (theme) => set({ theme }),
      toggleTheme: () => set({ theme: get().theme === "dark" ? "light" : "dark" }),
      setLocale: (locale) => set({ locale }),
      setNavCollapsed: (navCollapsed) => set({ navCollapsed }),
      setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
    }),
    { name: "orch-studio-ui" },
  ),
);
