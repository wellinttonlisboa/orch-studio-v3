import { expect, test } from "@playwright/test";
import { type E2EEnv, loadE2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test("a project without a tracker leads to its settings", async ({ page }) => {
  await seedEnglishUi(page, env.projectId);
  await activateSampleProjectFromHub(page);
  await page.goto("/issues");
  await expect(page.getByTestId("issues-missing-connect")).toBeVisible({ timeout: 15_000 });
  await page.getByRole("link", { name: "Connect" }).click();
  await expect(page.getByTestId("settings-issue-source")).toBeVisible();
  await expect(page.getByTestId("settings-issue-address")).toBeVisible();
});
