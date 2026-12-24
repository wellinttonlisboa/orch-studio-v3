import type { Page } from "@playwright/test";

/** Forces English UI labels and stable catalog paging for E2E. */
export async function seedEnglishUi(page: Page) {
  await page.addInitScript(() => {
    const payload = {
      state: {
        themePreference: "dark",
        locale: "en",
        navCollapsed: false,
        activeProjectId: null,
        projectsViewMode: "cards",
        projectsPageSize: 60,
      },
      version: 3,
    };
    window.localStorage.setItem("orch-studio-ui", JSON.stringify(payload));
  });
}