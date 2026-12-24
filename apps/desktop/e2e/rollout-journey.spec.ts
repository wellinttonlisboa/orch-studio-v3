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

test.describe("Rollout journey", () => {
  test("homolog validation promote production complete release", async ({ page, request }) => {
    await activateSampleProject(page);
    await page.goto("/board");
    const title = `E2E rollout ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();
    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
    await page.getByRole("tab", { name: "Rollout" }).click();
    await expect(page.getByTestId("card-rollout-panel")).toBeVisible();

    const homolog = page.getByTestId("rollout-homolog-deployment");
    await homolog.getByLabel("Version").fill("1.2.3-rc1");
    await homolog.getByLabel("Feature flag").fill("e2e.rollout");
    await homolog.getByLabel("Rollout %").fill("100");
    await homolog.getByLabel("Pipeline URL").fill("https://ci.example.com/e2e/1");
    await homolog.getByRole("button", { name: "Save deployment" }).click();

    const validations = page.locator("[data-testid^=rollout-validation-]");
    await expect(validations.first()).toBeVisible({ timeout: 10_000 });
    const count = await validations.count();
    for (let index = 0; index < count; index += 1) {
      const row = validations.nth(index);
      await row.getByRole("button", { name: "Mark passed" }).click();
    }

    await page.getByTestId("rollout-promote-production").click();
    await page.getByTestId("rollout-tab-production").click();
    const production = page.getByTestId("rollout-production-deployment");
    await production.getByLabel("Version").fill("1.2.3");
    await production.getByLabel("Feature flag").fill("e2e.rollout");
    await production.getByLabel("Rollout %").fill("25");
    await production.getByLabel("Pipeline URL").fill("https://ci.example.com/e2e/2");
    await production.getByRole("button", { name: "Save deployment" }).click();

    await expect(page.getByTestId("rollout-complete-release")).toBeEnabled({ timeout: 15_000 });
    await page.getByTestId("rollout-complete-release").click();
    await expect(page.getByTestId("rollout-complete-release")).toBeDisabled({ timeout: 15_000 });
    await expect(page.getByTestId("rollout-release-preview")).toBeVisible({ timeout: 15_000 });

    const rolloutRes = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/board/cards/${cardId}/rollout`,
    );
    expect(rolloutRes.ok()).toBeTruthy();
    const rolloutBody = (await rolloutRes.json()) as { has_release_markdown?: boolean };
    expect(rolloutBody.has_release_markdown).toBe(true);

    const boardRes = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    expect(boardRes.ok()).toBeTruthy();
    const boardBody = (await boardRes.json()) as { cards: { id: string; status: string }[] };
    const saved = boardBody.cards.find((card) => card.id === cardId);
    expect(saved?.status).toBe("done");
  });
});