import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi, createBoardCard } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("Kanban v2 journey", () => {
  test("board columns, filters, journey bar, and card journey route", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.setViewportSize({ width: 1024, height: 800 });
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("board-column-needs_you")).toBeVisible();
    await expect(page.getByTestId("board-column-working")).toBeVisible();
    await expect(page.getByTestId("board-column-waiting")).toBeVisible();
    await expect(page.getByTestId("board-column-in_review")).toBeVisible();
    await expect(page.getByTestId("board-column-done")).toBeVisible();
    const done = await page.getByTestId("board-column-done").boundingBox();
    expect(done).toBeTruthy();
    expect((done?.x ?? 0) + (done?.width ?? 0)).toBeLessThanOrEqual(1024);
    await page.getByTestId("board-agent-filter").click();
    await expect(page.getByTestId("board-toolbar-status")).toBeVisible();
    await expect(page.getByTestId("board-toolbar-stage")).toBeVisible();
    await expect(page.getByTestId("board-filter-mine")).toBeVisible();
    await expect(page.getByTestId("board-search")).toBeVisible();

    await page.getByTestId("board-toolbar-stage").click();
    await page.getByTestId("board-view-kanban").click();
    await page.getByTestId("board-agent-filter").click();
    await page.getByTestId("board-filter-mine").click();

    const title = `E2E v2 ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: title })).toBeVisible({
      timeout: 10_000,
    });

    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    await expect(card.getByTestId("kanban-card-diff")).toBeVisible();
    await expect(card.getByTestId("kanban-card-stage")).toBeVisible();
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();
    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("card-journey-stepper")).toBeVisible();
    await expect(page.getByTestId("card-gate-1")).toBeVisible();
    await page.getByTestId("card-gate-1").click();
    await page.getByTestId("card-journey-tab-live").click();
    await expect(page.getByTestId("live-execution-panel")).toBeVisible();
  });

  test("settings delivery labels section", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/settings");
    await page.getByTestId("settings-nav-labels").click();
    await expect(page.getByTestId("settings-delivery-labels")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("settings-label-add")).toBeVisible();
  });
});