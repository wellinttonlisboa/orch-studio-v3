import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

async function openFirstCardJourney(page: import("@playwright/test").Page) {
  await seedEnglishUi(page, env.projectId);
  await page.goto("/board");
  const card = page.getByTestId("kanban-card").first();
  await expect(card).toBeVisible({ timeout: 20_000 });
  const cardId = await card.getAttribute("data-card-id");
  expect(cardId).toBeTruthy();
  await page.goto(`/board/${cardId}`);
  await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
  return cardId as string;
}

test.describe("Guided review journey", () => {
  test("runs checks, shows traceability, and approves Gate 4", async ({ page }) => {
    await openFirstCardJourney(page);
    await page.getByRole("tab", { name: "Review" }).click();
    await expect(page.getByTestId("card-review-panel")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("card-review-run-checks").click();
    await expect(page.getByTestId("card-review-tab-traceability")).toBeVisible();
    await page.getByTestId("card-review-tab-traceability").click();
    await expect(page.getByText("AC-1")).toBeVisible({ timeout: 15_000 });
    await page.getByRole("tab", { name: "Gate 4" }).click();
    await page.getByTestId("card-review-approve-verdict").click();
    await expect(
      page.getByTestId("card-review-panel").getByText("Approved", { exact: true }).first(),
    ).toBeVisible({ timeout: 15_000 });
  });
});