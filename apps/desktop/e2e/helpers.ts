import { expect, type APIRequestContext, type Page } from "@playwright/test";

/** Forces English UI labels and stable catalog paging for E2E. */
/** Forces English UI before app bundle reads persisted settings. */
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
    document.documentElement.lang = "en";
  }, activeProjectId);
}

/** Re-applies English after settings hydration on the current document. */
export async function ensureEnglishUi(page: Page, activeProjectId: string | null = null) {
  await page.evaluate((activeId: string | null) => {
    const raw = window.localStorage.getItem("orch-studio-ui");
    const prev = raw ? (JSON.parse(raw) as { state?: Record<string, unknown> }) : { state: {} };
    const payload = {
      state: {
        ...prev.state,
        locale: "en",
        activeProjectId: activeId ?? prev.state?.activeProjectId ?? null,
      },
      version: 4,
    };
    window.localStorage.setItem("orch-studio-ui", JSON.stringify(payload));
    document.documentElement.lang = "en";
  }, activeProjectId);
  await page.reload();
}

/** Resets machine-wide app settings so AppShell hydration keeps English labels. */
/** Opens a project from the hub via search + Open (activates workspace context). */
export async function activateSampleProjectFromHub(
  page: Page,
  searchLabel = "E2E Sample",
) {
  await page.goto("/projects");
  await expect(page.getByTestId("projects-catalog-search")).toBeVisible({ timeout: 20_000 });
  await page.getByTestId("projects-catalog-search").fill(searchLabel);
  const open = page.getByTestId("hub-project-open").first();
  await expect(open).toBeVisible({ timeout: 10_000 });
  await open.click();
  await page.waitForURL(/\/board/, { timeout: 15_000 });
}

/** Chooses a row in an `OrchEntityPicker` popover (rendered as a dialog + cmdk list). */
export async function pickOrchEntityPickerOption(page: Page, triggerTestId: string, label: string) {
  await page.getByTestId(triggerTestId).click();
  const dialog = page.locator('[data-slot="popover-content"][data-state="open"]');
  await expect(dialog).toBeVisible();
  await dialog.getByRole("option", { name: label }).click();
}

export async function ensureServerEnglishSettings(request: APIRequestContext, apiUrl: string) {
  await request.put(`${apiUrl}/api/settings`, {
    data: {
      theme: "system",
      language: "en",
      developer_name: null,
      developer_email: null,
      developer_handle: null,
      global_agent_kind: null,
      stage_agent_kinds: {},
    },
  });
}