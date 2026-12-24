import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { ensureEnglishUi, ensureServerEnglishSettings, seedEnglishUi } from "./helpers";

let env: E2EEnv;

async function isOrchServerReady(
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
    if (await isOrchServerReady(request, env.apiUrl, env.projectId)) {
      await ensureServerEnglishSettings(request, env.apiUrl);
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("orch-server E2E seed did not become ready in time");
});

async function activateSampleProject(page: import("@playwright/test").Page) {
  await seedEnglishUi(page, env.projectId);
  await page.goto("/projects");
  await expect(page.getByTestId("projects-catalog-search")).toBeVisible({ timeout: 20_000 });
  await page.getByTestId("projects-catalog-search").fill("E2E Sample");
  const row = page.getByTestId("catalog-project-row").filter({ hasText: "E2E Sample" }).first();
  await expect(row).toBeVisible({ timeout: 10_000 });
  const setActive = row.getByTestId("catalog-set-active");
  if (await setActive.isEnabled()) {
    await setActive.click();
  } else {
    await expect(row.getByTestId("catalog-active-badge")).toBeVisible();
  }
}

test.describe("Orch Studio core journeys", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
  });

  test("loads workspace overview over HTTP transport", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("main").getByText("Overview")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByRole("main").getByText("HTTP", { exact: true })).toBeVisible();
    await expect(page.getByRole("main").getByText("3.0.0")).toBeVisible();
  });

  test("board card persists after creation flow", async ({ page, request }) => {
    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    expect(board.ok()).toBeTruthy();
    const body = (await board.json()) as { cards: { title: string }[] };
    expect(body.cards.some((card) => card.title.includes(env.cardTitleFragment))).toBeTruthy();

    await activateSampleProject(page);
    await page.goto("/board");
    await expect(page.getByText(env.cardTitleFragment)).toBeVisible();

    const uniqueTitle = `E2E card ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(uniqueTitle);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByText(uniqueTitle)).toBeVisible();

    await page.reload();
    await expect(page.getByText(uniqueTitle)).toBeVisible();
  });

  test("command palette search handles quotes without crashing", async ({ page }) => {
    await activateSampleProject(page);
    await page.goto("/");
    await page.getByRole("button", { name: /Open command palette/i }).click();
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    const searchInput = dialog.getByRole("textbox");
    await searchInput.fill("Quoted");
    await expect(
      dialog.getByRole("button", { name: new RegExp(env.cardTitleFragment) }),
    ).toBeVisible({ timeout: 15_000 });
    await searchInput.fill('"""');
    await expect(dialog.getByRole("alert")).toHaveCount(0);
  });

  test("settings sections render", async ({ page }) => {
    await page.goto("/settings");
    await expect(page.getByRole("heading", { name: "Settings" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Developer profile" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Devices & notifications" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Updates" })).toBeVisible();
    await expect(page.getByText("Installed version")).toBeVisible();
    await expect(page.getByRole("main").getByText("3.0.0")).toBeVisible();
    await expect(
      page.getByText("Auto-update is not available in browser or dev runtimes."),
    ).toBeVisible();
  });

  test("skills and quality views render with scope switcher", async ({ page }) => {
    await activateSampleProject(page);
    await page.goto("/skills");
    await expect(page.getByRole("heading", { name: "Skills" })).toBeVisible();
    await expect(page.getByTestId("skills-scope-switcher")).toBeVisible();
    await page.goto("/quality");
    await expect(page.getByRole("heading", { name: "Quality & cost" })).toBeVisible();
    await expect(page.getByTestId("quality-scope-switcher")).toBeVisible();
  });

  test("sidebar shows delivery groups and project chip", async ({ page }) => {
    await activateSampleProject(page);
    await page.goto("/");
    const sidebar = page.getByTestId("app-sidebar");
    await expect(sidebar.getByText("Delivery")).toBeVisible();
    await expect(sidebar.getByTestId("sidebar-active-project-chip")).toBeVisible();
    await expect(page.getByTestId("sidebar-nav-board")).toBeVisible();
    await page.getByTestId("sidebar-nav-changes").click();
    await expect(page).toHaveURL(/\/changes$/);
  });

  test("board card moves through staging and reloads without errors", async ({
    page,
    request,
  }) => {
    await activateSampleProject(page);
    await page.goto("/board");
    const uniqueTitle = `E2E staging ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(uniqueTitle);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByText(uniqueTitle)).toBeVisible();

    const boardUrl = `${env.apiUrl}/api/projects/${env.projectId}/board`;
    const board = await request.get(boardUrl);
    expect(board.ok()).toBeTruthy();
    type BoardCard = { id: string; title: string; status: string };
    const body = (await board.json()) as { cards: BoardCard[] };
    let saved = body.cards.find((card) => card.title === uniqueTitle);
    expect(saved).toBeTruthy();
    for (const status of ["with_agent", "staging", "done"] as const) {
      if (!saved) {
        break;
      }
      const move = await request.post(
        `${env.apiUrl}/api/projects/${env.projectId}/board/cards/${saved.id}/move`,
        {
          headers: { "content-type": "application/json" },
          data: { status, force_override: true },
        },
      );
      expect(move.ok()).toBeTruthy();
      const reloaded = await request.get(boardUrl);
      const reloadedBody = (await reloaded.json()) as { cards: BoardCard[] };
      saved = reloadedBody.cards.find((card) => card.title === uniqueTitle);
    }
    if (saved?.status !== "done") {
      const move = await request.post(
        `${env.apiUrl}/api/projects/${env.projectId}/board/cards/${saved?.id}/move`,
        {
          headers: { "content-type": "application/json" },
          data: { status: "done", force_override: true },
        },
      );
      expect(move.ok()).toBeTruthy();
      const reloaded = await request.get(boardUrl);
      const reloadedBody = (await reloaded.json()) as { cards: BoardCard[] };
      saved = reloadedBody.cards.find((card) => card.title === uniqueTitle);
    }
    expect(saved?.status).toBe("done");

    await page.reload();
    await expect(page.getByText(uniqueTitle)).toBeVisible();
    await expect(page.getByText("Unable to reach the Orch backend")).toHaveCount(0);
  });

  test("typed board card renders orchestration metadata", async ({ page, request }) => {
    await activateSampleProject(page);
    await page.goto("/board");
    const uniqueTitle = `E2E typed ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(uniqueTitle);
    await page.getByRole("combobox", { name: /Type|Tipo/i }).click();
    await page.getByRole("option", { name: "Hotfix" }).click();
    await page.getByRole("combobox", { name: /Size|Tamanho/i }).click();
    await page.getByRole("option", { name: "Small" }).click();
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: uniqueTitle });
    await expect(card).toBeVisible();
    await expect(card.getByText("Hotfix")).toBeVisible();
    await expect(card.getByText("Small")).toBeVisible();
    await expect(card.getByText("Specify")).toBeVisible();

    const boardUrl = `${env.apiUrl}/api/projects/${env.projectId}/board`;
    const board = await request.get(boardUrl);
    const body = (await board.json()) as {
      cards: { title: string; card_type: string; spec_dir: string; id: string }[];
    };
    const saved = body.cards.find((card) => card.title === uniqueTitle);
    expect(saved?.card_type).toBe("hotfix");
    expect(saved?.spec_dir).toContain(saved?.id ?? "");
  });

  test("language switching updates visible labels", async ({ page, request }) => {
    try {
      await page.goto("/settings");
      await expect(page.getByRole("button", { name: "Save settings" })).toBeVisible({
        timeout: 20_000,
      });
      await page.getByRole("main").getByRole("combobox", { name: "Language" }).click();
      await page.getByRole("listbox").getByRole("option", { name: "Portuguese (Brazil)" }).click();
      await page.getByRole("button", { name: "Save settings" }).click();
      await expect(page.getByRole("heading", { name: "Configurações" })).toBeVisible({
        timeout: 15_000,
      });
      await page.goto("/");
      await expect(page.getByRole("main").getByText("Visão geral")).toBeVisible();
      const bodyText = await page.locator("body").innerText();
      expect(bodyText).not.toMatch(/settings\.[a-z0-9_.-]+/);
      expect(bodyText).not.toMatch(/nav\.[a-z0-9_.-]+/);
    } finally {
      await ensureServerEnglishSettings(request, env.apiUrl);
    }
  });
});