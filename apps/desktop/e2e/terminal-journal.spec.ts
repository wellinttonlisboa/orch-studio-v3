import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { ensureEnglishUi, ensureServerEnglishSettings, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  await ensureServerEnglishSettings(request, env.apiUrl);
});

test.describe("Terminal & journal workspace", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/terminal");
    await ensureEnglishUi(page, env.projectId);
  });

  test("shows tab strip and journal tab", async ({ page }) => {
    await expect(page.getByTestId("terminal-workspace")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("terminal-tab").first()).toBeVisible();
    await page.getByTestId("terminal-tab").filter({ hasText: "Journal" }).click();
    await expect(page.getByTestId("journal-view")).toBeVisible();
  });

  test("opens new-terminal palette via keyboard shortcut", async ({ page }) => {
    await expect(page.getByTestId("terminal-workspace")).toBeVisible({ timeout: 15_000 });
    await page.keyboard.press("Control+T");
    await expect(page.getByTestId("new-terminal-palette")).toBeVisible();
    await expect(page.getByText("Global shell")).toBeVisible();
  });

  test("opens new-terminal palette via shift fallback shortcut", async ({ page }) => {
    await expect(page.getByTestId("terminal-workspace")).toBeVisible({ timeout: 15_000 });
    await page.keyboard.press("Control+Shift+T");
    await expect(page.getByTestId("new-terminal-palette")).toBeVisible();
  });
});