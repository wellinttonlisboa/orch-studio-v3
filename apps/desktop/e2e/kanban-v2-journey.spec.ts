import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

async function activateSampleProject(page: import("@playwright/test").Page) {
  await seedEnglishUi(page, env.projectId);
  await page.goto("/projects");
  const row = page.getByTestId("catalog-project-row").filter({ hasText: "E2E Sample" }).first();
  await expect(row).toBeVisible({ timeout: 20_000 });
  const setActive = row.getByTestId("catalog-set-active");
  if (await setActive.isEnabled()) {
    await setActive.click();
  }
}

test.describe("Kanban v2 journey", () => {
  test("board columns, filters, and card journey route", async ({ page }) => {
    await activateSampleProject(page);
    await page.goto("/board");
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("board-column-with_agent")).toBeVisible();
    await expect(page.getByTestId("board-column-waiting")).toBeVisible();
    await expect(page.getByTestId("board-filter-feature")).toBeVisible();

    const title = `E2E v2 ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(title);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByText(title)).toBeVisible({ timeout: 10_000 });

    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();
    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("card-gate-1")).toBeVisible();
    await page.getByTestId("card-gate-1").click();
    await page.getByTestId("card-journey-tab-live").click();
    await expect(page.getByTestId("live-execution-panel")).toBeVisible();
  });
});