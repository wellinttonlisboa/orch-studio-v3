import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { ProjectOrder } from "@/domain/project/projectOrder";
import type { ProjectViewMode } from "@/domain/project/projectRow";
import type { SupportedLocale } from "@/i18n";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";
export type SidebarDisplayMode = "expanded" | "rail";

interface UiState {
  themePreference: ThemePreference;
  locale: SupportedLocale;
  sidebarMode: SidebarDisplayMode;
  activeProjectId: string | null;
  projectsViewMode: ProjectViewMode;
  projectsOrder: ProjectOrder;
  setThemePreference: (theme: ThemePreference) => void;
  setLocale: (locale: SupportedLocale) => void;
  setSidebarMode: (mode: SidebarDisplayMode) => void;
  setActiveProjectId: (projectId: string | null) => void;
  setProjectsViewMode: (mode: ProjectViewMode) => void;
  setProjectsOrder: (order: ProjectOrder) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      themePreference: "light",
      locale: "en",
      sidebarMode: "expanded",
      activeProjectId: null,
      projectsViewMode: "cards",
      projectsOrder: "opened",
      setThemePreference: (themePreference) => set({ themePreference }),
      setLocale: (locale) => set({ locale }),
      setSidebarMode: (sidebarMode) => set({ sidebarMode }),
      setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
      setProjectsViewMode: (projectsViewMode) => set({ projectsViewMode }),
      setProjectsOrder: (projectsOrder) => set({ projectsOrder }),
    }),
    {
      name: "code-studio-ui",
      version: 6,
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
        }
        if (fromVersion < 4) {
          const legacyCollapsed = Boolean(state.navCollapsed);
          state.sidebarMode = legacyCollapsed ? "rail" : "expanded";
        }
        if (fromVersion < 5) {
          state.sidebarMode = "rail";
        }
        delete state.navCollapsed;
        delete state.sidebarGroupsCollapsed;
        delete state.hiddenSidebarNavItemIds;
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
