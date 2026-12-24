import type { Page } from "@playwright/test";

/** Forces English UI labels and stable catalog paging for E2E. */
export async function seedEnglishUi(page: Page, activeProjectId: string | null = null) {
  await page.addInitScript((activeId: string | null) => {
    const payload = {
      state: {
        themePreference: "dark",
        locale: "en",
        navCollapsed: false,
        sidebarMode: "expanded",
        sidebarGroupsCollapsed: { delivery: false, engineering: false, workspace: false },
        hiddenSidebarNavItemIds: [],
        activeProjectId: activeId,
        projectsViewMode: "cards",
        projectsPageSize: 60,
      },
      version: 4,
    };
    window.localStorage.setItem("orch-studio-ui", JSON.stringify(payload));
  }, activeProjectId);
}