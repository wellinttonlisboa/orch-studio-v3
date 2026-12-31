import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub,
  ensureEnglishUi,
  ensureServerEnglishSettings,
  pickEntityPickerOption,
  seedEnglishUi, createBoardCard } from "./helpers";

let env: E2EEnv;

async function isServerReady(
  request: import("@playwright/test").APIRequestContext,
  apiUrl: string,
  projectId: string,
): Promise<boolean> {
  try {
    const health = await request.get(`${apiUrl}/api/health`);
    const projects = await request.get(`${apiUrl}/api/projects`);
    if (!health.ok() || !projects.ok()) {
      return false;
    }
    const list = (await projects.json()) as { id: string }[];
    return list.some((project) => project.id === projectId);
  } catch {
    return false;
  }
}

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  for (let attempt = 0; attempt < 120; attempt += 1) {
    if (await isServerReady(request, env.apiUrl, env.projectId)) {
      await ensureServerEnglishSettings(request, env.apiUrl);
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("code-server E2E seed did not become ready in time");
});

test.describe("Code Studio core journeys", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
  });

  test("loads workspace overview over HTTP transport", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByTestId("home-overview")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("home-projects")).toBeVisible();
    // Nothing was spent in the sample project.
    await expect(page.getByTestId("home-spend")).toHaveCount(0);
    await expect(page.getByRole("contentinfo").getByText("HTTP", { exact: true })).toBeAttached();
    await expect(page.getByRole("contentinfo").getByText("3.0.0")).toBeAttached();
  });

  test("board card persists after creation flow", async ({ page, request }) => {
    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    expect(board.ok()).toBeTruthy();
    const body = (await board.json()) as { cards: { title: string }[] };
    expect(body.cards.some((card) => card.title.includes(env.cardTitleFragment))).toBeTruthy();

    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    await expect(
      page.getByTestId("kanban-card").filter({ hasText: env.cardTitleFragment }).first(),
    ).toBeVisible();

    const uniqueTitle = `E2E card ${Date.now()}`;
    await createBoardCard(page, uniqueTitle);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: uniqueTitle })).toBeVisible();

    await page.reload();
    await expect(page.getByTestId("kanban-card").filter({ hasText: uniqueTitle })).toBeVisible();
  });

  test("command palette search handles quotes without crashing", async ({ page }) => {
    await activateSampleProjectFromHub(page);
    await page.goto("/");
    await page.getByRole("button", { name: /Open command palette/i }).click();
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    const searchInput = page.getByTestId("command-palette-input");
    await searchInput.fill('"""');
    await expect(dialog.getByRole("alert")).toHaveCount(0);
    await searchInput.fill(env.cardTitleFragment.slice(0, 8));
    await expect(dialog).toBeVisible();
  });

  test("settings sections render", async ({ page }) => {
    await page.goto("/settings?scope=general");
    await expect(page.getByRole("heading", { name: "Settings", exact: true })).toBeVisible();
    await page.getByTestId("settings-nav-appearance").click();
    await expect(page.getByRole("heading", { name: "Developer profile" })).toBeVisible();
    await page.getByTestId("settings-nav-devices").click();
    await expect(page.getByRole("heading", { name: "Devices & notifications" })).toBeVisible();
    await page.getByTestId("settings-nav-updatesSupport").click();
    await expect(page.getByRole("heading", { name: "Updates", exact: true })).toBeVisible();
    await expect(page.getByText("Installed version")).toBeVisible();
    await expect(page.getByRole("contentinfo").getByText("3.0.0")).toBeAttached();
    await expect(
      page.getByText("Auto-update is not available in browser or dev runtimes."),
    ).toBeVisible();
  });

  test("skills and quality views render with scope switcher", async ({ page }) => {
    await activateSampleProjectFromHub(page);
    await page.goto("/skills");
    await expect(page.getByRole("heading", { name: "Skills" })).toBeVisible();
    await expect(page.getByTestId("skills-scope-switcher")).toBeVisible();
    await page.goto("/quality");
    await expect(page.getByRole("heading", { name: "Quality & cost" })).toBeVisible();
    await expect(page.getByTestId("quality-scope-switcher")).toBeVisible();
  });

  test("sidebar shows delivery groups", async ({ page }) => {
    await activateSampleProjectFromHub(page);
    await page.goto("/");
    const sidebar = page.getByTestId("app-sidebar");
    await expect(sidebar).toBeVisible();
    await expect(page.getByTestId("sidebar-nav-board")).toBeVisible();
    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-changes").click();
    await expect(page).toHaveURL(/\/changes$/);
  });

  test("a card in release shows in homologation after a reload", async ({ page, request }) => {
    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    const uniqueTitle = `E2E release ${Date.now()}`;
    await createBoardCard(page, uniqueTitle);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: uniqueTitle })).toBeVisible();

    const boardUrl = `${env.apiUrl}/api/projects/${env.projectId}/board`;
    const board = await request.get(boardUrl);
    expect(board.ok()).toBeTruthy();
    const body = (await board.json()) as { cards: { id: string; title: string }[] };
    const saved = body.cards.find((card) => card.title === uniqueTitle);
    const approveUrl = `${env.apiUrl}/api/projects/${env.projectId}/cards/${saved?.id}/gates/approve`;
    for (const gate of ["spec", "plan", "prompts", "verdict"]) {
      const approved = await request.post(approveUrl, {
        headers: { "content-type": "application/json" },
        data: { gate },
      });
      expect(approved.ok()).toBeTruthy();
    }

    await page.reload();
    await expect(page.getByTestId("kanban-card").filter({ hasText: uniqueTitle })).toBeVisible();
    await expect(page.getByTestId("board-column-needs_you").or(page.getByTestId("board-column-waiting")).getByText(uniqueTitle)).toBeVisible();
    await expect(page.getByText("Unable to reach the Code Studio backend")).toHaveCount(0);
  });

  test("a board card shows its size and its stages", async ({ page, request }) => {
    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
    const uniqueTitle = `E2E sized ${Date.now()}`;
    await createBoardCard(page, uniqueTitle);
    await pickEntityPickerOption(page, "board-new-card-size", "Small");
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: uniqueTitle });
    await expect(card).toBeVisible();
    await expect(card.getByTestId("kanban-card-stage")).toBeVisible();

    const boardUrl = `${env.apiUrl}/api/projects/${env.projectId}/board`;
    const board = await request.get(boardUrl);
    const body = (await board.json()) as {
      cards: { title: string; card_size: string; spec_dir: string; id: string }[];
    };
    const saved = body.cards.find((card) => card.title === uniqueTitle);
    expect(saved?.card_size).toBe("small");
    expect(saved?.spec_dir).toContain(saved?.id ?? "");
  });

  test("language switching updates visible labels", async ({ page, request }) => {
    try {
      await page.goto("/settings?scope=general&section=appearance");
      await expect(page.getByTestId("settings-appearance")).toBeVisible({ timeout: 20_000 });
      await page.getByRole("main").getByRole("combobox", { name: "Language" }).click();
      await page.getByRole("listbox").getByRole("option", { name: "Portuguese (Brazil)" }).click();
      await expect(page.getByRole("heading", { name: "Configurações", exact: true })).toBeVisible({
        timeout: 15_000,
      });
      await page.goto("/");
      await expect(page.getByTestId("home-overview")).toBeVisible();
      await expect(page.getByRole("main").getByText("Uso de hoje")).toBeVisible();
      await expect(page.getByRole("main").getByText("Começar")).toBeVisible();
      const bodyText = await page.locator("body").innerText();
      expect(bodyText).not.toMatch(/settings\.[a-z0-9_.-]+/);
      expect(bodyText).not.toMatch(/nav\.[a-z0-9_.-]+/);
    } finally {
      await ensureServerEnglishSettings(request, env.apiUrl);
    }
  });
});