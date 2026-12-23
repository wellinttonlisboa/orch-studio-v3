import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { SupportedLocale } from "@/i18n";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

interface UiState {
  themePreference: ThemePreference;
  locale: SupportedLocale;
  navCollapsed: boolean;
  activeProjectId: string | null;
  setThemePreference: (theme: ThemePreference) => void;
  setLocale: (locale: SupportedLocale) => void;
  setNavCollapsed: (collapsed: boolean) => void;
  setActiveProjectId: (projectId: string | null) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      themePreference: "dark",
      locale: "en",
      navCollapsed: false,
      activeProjectId: null,
      setThemePreference: (themePreference) => set({ themePreference }),
      setLocale: (locale) => set({ locale }),
      setNavCollapsed: (navCollapsed) => set({ navCollapsed }),
      setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
    }),
    {
      name: "orch-studio-ui",
      version: 2,
      migrate: (persisted) => {
        const state = persisted as Record<string, unknown>;
        if (state.theme && !state.themePreference) {
          state.themePreference = state.theme === "light" ? "light" : "dark";
          delete state.theme;
        }
        return state as unknown as UiState;
      },
    },
  ),
);

/** Resolves persisted preference against `prefers-color-scheme`. */
export function resolveTheme(preference: ThemePreference, prefersDark: boolean): ResolvedTheme {
  if (preference === "system") {
    return prefersDark ? "dark" : "light";
  }
  return preference;
}
