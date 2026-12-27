import { expect, test } from "@playwright/test";
import { type E2EEnv, loadE2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test("a project without a remote says so and leads to Git", async ({ page }) => {
  await seedEnglishUi(page, env.projectId);
  await activateSampleProjectFromHub(page);
  await page.goto("/merge-requests");
  await expect(page.getByTestId("merge-requests-elsewhere")).toBeVisible({ timeout: 15_000 });
  await expect(page.getByRole("link", { name: "See Git" })).toBeVisible();
});
