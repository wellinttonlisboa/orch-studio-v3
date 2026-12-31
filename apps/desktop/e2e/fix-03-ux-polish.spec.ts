import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import {
  activateSampleProjectFromHub,
  ensureEnglishUi,
  ensureServerEnglishSettings,
  seedEnglishUi,
} from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  await ensureServerEnglishSettings(request, env.apiUrl);
});

test.describe("Fix-03 UX polish", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
  });

  test("card journey uses single tab level and guards advance when gate pending", async ({
    page,
    request,
  }) => {
    const title = `Fix03 ${Date.now()}`;
    await page.goto("/board");
    await page.getByTestId("board-new-card-title").fill(title);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: title })).toBeVisible();

    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    const body = (await board.json()) as { cards: { id: string; title: string }[] };
    const card = body.cards.find((item) => item.title === title);
    expect(card).toBeTruthy();
    const cardId = card?.id ?? "";

    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("card-workbench-tabs")).toHaveCount(0);
    await expect(page.getByTestId("card-refinement-qa")).toBeVisible();
    await page.getByTestId("card-journey-tab-spec").click();
    await expect(page.getByTestId("card-journey-refine-spec")).toBeVisible();
    await page.getByTestId("card-journey-tab-plan").click();
    await expect(page.getByTestId("card-journey-plan-documents")).toBeVisible();
    await page.getByTestId("card-journey-tab-tasks").click();
    await expect(page.getByTestId("card-tasks")).toBeVisible();

    const advance = page.getByTestId("card-journey-advance");
    await expect(advance).toBeDisabled();
    await expect(page.getByTestId("card-journey-advance-block-inline")).toBeVisible();
  });

  test("sidebar shows Agents label and changes breadcrumb", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByTestId("sidebar-more-trigger").click();
    await expect(page.getByTestId("sidebar-more-link-agents")).toBeVisible();
    await expect(page.getByTestId("sidebar-nav-scroll")).toBeVisible();
    await page.goto("/changes");
    await expect(page.getByText("Changes", { exact: true }).first()).toBeVisible();
  });
});