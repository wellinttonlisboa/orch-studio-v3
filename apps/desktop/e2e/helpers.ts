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
      version: 6,
    };
    window.localStorage.setItem("code-studio-ui", JSON.stringify(payload));
    document.documentElement.lang = "en";
  }, activeProjectId);
}

/** Re-applies English after settings hydration on the current document. */
export async function ensureEnglishUi(page: Page, activeProjectId: string | null = null) {
  await page.evaluate((activeId: string | null) => {
    const raw = window.localStorage.getItem("code-studio-ui");
    const prev = raw ? (JSON.parse(raw) as { state?: Record<string, unknown> }) : { state: {} };
    const payload = {
      state: {
        ...prev.state,
        locale: "en",
        activeProjectId: activeId ?? prev.state?.activeProjectId ?? null,
      },
      version: 6,
    };
    window.localStorage.setItem("code-studio-ui", JSON.stringify(payload));
    document.documentElement.lang = "en";
  }, activeProjectId);
  await page.reload();
}

/** Resets machine-wide app settings so AppShell hydration keeps English labels. */
/** Opens a project from the hub with its Open button (activates workspace context). */
export async function activateSampleProjectFromHub(
  page: Page,
  projectName = "E2E Sample",
) {
  await page.goto("/projects");
  const card = page.getByRole("article", { name: projectName, exact: true });
  const open = card.getByTestId("hub-project-open");
  await expect(open).toBeVisible({ timeout: 20_000 });
  await open.click();
  await page.waitForURL(/\/board/, { timeout: 15_000 });
  await dismissPendingWorktreeAsks(page);
  await revealBoardCards(page);
}

/** Loads every paginated board column so a card past the first page is reachable. */
export async function revealBoardCards(page: Page) {
  for (let attempt = 0; attempt < 20; attempt += 1) {
    const more = page.locator('[data-testid^="board-load-more-"]').first();
    if (!(await more.isVisible().catch(() => false))) {
      return;
    }
    await more.click();
  }
}

/** Answers leftover worktree-removal asks so later board actions stay reachable. */
export async function dismissPendingWorktreeAsks(page: Page) {
  const dialog = page.getByTestId("remove-worktree-dialog");
  await dialog.waitFor({ state: "visible", timeout: 2_000 }).catch(() => undefined);
  for (let attempt = 0; attempt < 16; attempt += 1) {
    if (!(await dialog.isVisible().catch(() => false))) {
      return;
    }
    const title = await dialog.innerText();
    const keep = page.getByTestId("remove-worktree-keep");
    await expect(keep).toBeEnabled({ timeout: 10_000 });
    await keep.click({ force: true });
    await expect
      .poll(async () => {
        if (!(await dialog.isVisible().catch(() => false))) {
          return "gone";
        }
        return (await dialog.innerText()) === title ? "same" : "next";
      })
      .not.toBe("same");
  }
}

/** Opens + New card and creates a card from the board header. */
export async function createBoardCard(page: Page, title: string) {
  await dismissPendingWorktreeAsks(page);
  const titleField = page.getByTestId("board-new-card-title");
  if (!(await titleField.isVisible().catch(() => false))) {
    await page.getByTestId("board-new-card").click();
  }
  await titleField.fill(title);
}

/** Chooses a row in an `EntityPicker` popover (rendered as a dialog + cmdk list). */
export async function pickEntityPickerOption(page: Page, triggerTestId: string, label: string) {
  await page.getByTestId(triggerTestId).click();
  const dialog = page.locator('[data-slot="popover-content"][data-state="open"]').last();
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
    },
  });
}