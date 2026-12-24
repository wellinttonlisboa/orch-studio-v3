import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { ProjectCatalogViewMode } from "@/domain/project/projectCatalogFilter";
import type { SupportedLocale } from "@/i18n";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

interface UiState {
  themePreference: ThemePreference;
  locale: SupportedLocale;
  navCollapsed: boolean;
  activeProjectId: string | null;
  projectsViewMode: ProjectCatalogViewMode;
  projectsPageSize: number;
  setThemePreference: (theme: ThemePreference) => void;
  setLocale: (locale: SupportedLocale) => void;
  setNavCollapsed: (collapsed: boolean) => void;
  setActiveProjectId: (projectId: string | null) => void;
  setProjectsViewMode: (mode: ProjectCatalogViewMode) => void;
  setProjectsPageSize: (size: number) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      themePreference: "dark",
      locale: "en",
      navCollapsed: false,
      activeProjectId: null,
      projectsViewMode: "cards",
      projectsPageSize: 60,
      setThemePreference: (themePreference) => set({ themePreference }),
      setLocale: (locale) => set({ locale }),
      setNavCollapsed: (navCollapsed) => set({ navCollapsed }),
      setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
      setProjectsViewMode: (projectsViewMode) => set({ projectsViewMode }),
      setProjectsPageSize: (projectsPageSize) => set({ projectsPageSize }),
    }),
    {
      name: "orch-studio-ui",
      version: 3,
      migrate: (persisted, fromVersion) => {
        const state = persisted as Record<string, unknown>;
        if (fromVersion < 2 && state.theme && !state.themePreference) {
          state.themePreference = state.theme === "light" ? "light" : "dark";
          delete state.theme;
        }
        if (fromVersion < 3) {
          if (state.projectsViewMode === undefined) {
            state.projectsViewMode = "cards";
          }
          if (state.projectsPageSize === undefined) {
            state.projectsPageSize = 60;
          }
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
