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
  const feature = page.getByTestId("merge-requests-feature");
  await expect(feature).toBeVisible({ timeout: 15_000 });
  await expect(feature.getByText("Bankslip PDF layout fix")).toBeVisible();
  await expect(feature.getByText("Pix settlement events")).toBeVisible();
});
