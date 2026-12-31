import { expect, test } from "@playwright/test";
import { type E2EEnv, loadE2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test("the sample project lists its open merge requests", async ({ page }) => {
  await seedEnglishUi(page, env.projectId);
  await activateSampleProjectFromHub(page);
  await page.goto("/merge-requests");
  await expect(page.getByTestId("merge-requests-feature")).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("Bankslip PDF layout fix")).toBeVisible();
  await expect(page.getByText("Pix settlement events")).toBeVisible();
});
