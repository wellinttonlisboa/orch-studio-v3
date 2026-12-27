import { create } from "zustand";
import { persist } from "zustand/middleware";
import {
  defaultSidebarGroupCollapsed,
  SIDEBAR_NAV_ITEMS,
} from "@/domain/navigation/sidebarNavConfig";
import type { SidebarNavGroupId, SidebarNavItemId } from "@/domain/navigation/sidebarNavItem";
import type { ProjectCatalogViewMode } from "@/domain/project/projectCatalogFilter";
import type { SupportedLocale } from "@/i18n";

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";
export type SidebarDisplayMode = "expanded" | "rail";

interface UiState {
  themePreference: ThemePreference;
  locale: SupportedLocale;
  /** @deprecated use sidebarMode */
  navCollapsed: boolean;
  sidebarMode: SidebarDisplayMode;
  sidebarGroupsCollapsed: Record<SidebarNavGroupId, boolean>;
  hiddenSidebarNavItemIds: SidebarNavItemId[];
  activeProjectId: string | null;
  projectsViewMode: ProjectCatalogViewMode;
  projectsPageSize: number;
  setThemePreference: (theme: ThemePreference) => void;
  setLocale: (locale: SupportedLocale) => void;
  setNavCollapsed: (collapsed: boolean) => void;
  setSidebarMode: (mode: SidebarDisplayMode) => void;
  toggleSidebarGroup: (group: SidebarNavGroupId) => void;
  setSidebarGroupCollapsed: (group: SidebarNavGroupId, collapsed: boolean) => void;
  hideSidebarNavItem: (id: SidebarNavItemId) => void;
  showSidebarNavItem: (id: SidebarNavItemId) => void;
  setHiddenSidebarNavItemIds: (ids: SidebarNavItemId[]) => void;
  setActiveProjectId: (projectId: string | null) => void;
  setProjectsViewMode: (mode: ProjectCatalogViewMode) => void;
  setProjectsPageSize: (size: number) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set, get) => ({
      themePreference: "dark",
      locale: "en",
      navCollapsed: true,
      sidebarMode: "rail",
      sidebarGroupsCollapsed: defaultSidebarGroupCollapsed(),
      hiddenSidebarNavItemIds: [],
      activeProjectId: null,
      projectsViewMode: "cards",
      projectsPageSize: 60,
      setThemePreference: (themePreference) => set({ themePreference }),
      setLocale: (locale) => set({ locale }),
      setNavCollapsed: (navCollapsed) =>
        set({
          navCollapsed,
          sidebarMode: navCollapsed ? "rail" : "expanded",
        }),
      setSidebarMode: (sidebarMode) =>
        set({
          sidebarMode,
          navCollapsed: sidebarMode === "rail",
        }),
      toggleSidebarGroup: (group) =>
        set({
          sidebarGroupsCollapsed: {
            ...get().sidebarGroupsCollapsed,
            [group]: !get().sidebarGroupsCollapsed[group],
          },
        }),
      setSidebarGroupCollapsed: (group, collapsed) =>
        set({
          sidebarGroupsCollapsed: {
            ...get().sidebarGroupsCollapsed,
            [group]: collapsed,
          },
        }),
      hideSidebarNavItem: (id) => {
        const item = SIDEBAR_NAV_ITEMS.find((entry) => entry.id === id);
        if (!item?.canHide || get().hiddenSidebarNavItemIds.includes(id)) {
          return;
        }
        set({ hiddenSidebarNavItemIds: [...get().hiddenSidebarNavItemIds, id] });
      },
      showSidebarNavItem: (id) =>
        set({
          hiddenSidebarNavItemIds: get().hiddenSidebarNavItemIds.filter((entry) => entry !== id),
        }),
      setHiddenSidebarNavItemIds: (hiddenSidebarNavItemIds) =>
        set({
          hiddenSidebarNavItemIds: hiddenSidebarNavItemIds.filter((id) => {
            const item = SIDEBAR_NAV_ITEMS.find((entry) => entry.id === id);
            return item?.canHide ?? false;
          }),
        }),
      setActiveProjectId: (activeProjectId) => set({ activeProjectId }),
      setProjectsViewMode: (projectsViewMode) => set({ projectsViewMode }),
      setProjectsPageSize: (projectsPageSize) => set({ projectsPageSize }),
    }),
    {
      name: "code-studio-ui",
      version: 5,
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
        if (fromVersion < 4) {
          const legacyCollapsed = Boolean(state.navCollapsed);
          state.sidebarMode = legacyCollapsed ? "rail" : "expanded";
          state.sidebarGroupsCollapsed = defaultSidebarGroupCollapsed();
          state.hiddenSidebarNavItemIds = [];
        }
        if (fromVersion < 5) {
          // The card has panels at both sides now: the menu begins narrow, and opens again by hand.
          state.navCollapsed = true;
          state.sidebarMode = "rail";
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
