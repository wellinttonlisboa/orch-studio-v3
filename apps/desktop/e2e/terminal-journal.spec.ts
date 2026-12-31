import { expect, test } from "@playwright/test";
import { type E2EEnv, loadE2EEnv } from "./env";
import { ensureEnglishUi, ensureServerEnglishSettings, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  await ensureServerEnglishSettings(request, env.apiUrl);
});

test.describe("Terminal panel & journal", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/journal");
    await ensureEnglishUi(page, env.projectId);
  });

  test("the journal has a page of its own", async ({ page }) => {
    await expect(page.getByTestId("journal-view")).toBeVisible({ timeout: 15_000 });
  });

  test("a terminal opens from the command palette and hides", async ({ page }) => {
    await page.getByTestId("command-palette-trigger").click();
    await page.getByTestId("command-palette-input").fill("New terminal");
    await page.getByTestId("command-palette-item-new-terminal").click();
    await expect(page.getByTestId("terminal-screen")).toBeVisible({ timeout: 15_000 });
    await expect(page.locator(".xterm").first()).toBeVisible();
    await page.getByRole("button", { name: "Hide" }).click();
    await expect(page.getByTestId("terminal-screen")).toBeHidden();
  });
});
