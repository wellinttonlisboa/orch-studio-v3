import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

async function seedLocale(page: import("@playwright/test").Page, locale: string) {
  await page.addInitScript((next: string) => {
    window.localStorage.setItem(
      "code-studio-ui",
      JSON.stringify({
        state: {
          themePreference: "light",
          locale: next,
          navCollapsed: false,
          sidebarMode: "expanded",
          hiddenSidebarNavItemIds: [],
          activeProjectId: null,
        },
        version: 6,
      }),
    );
  }, locale);
}

test.describe("parity i18n and settings", () => {
  test("the shell renders in English, Portuguese, and Spanish without missing keys", async ({
    page,
  }) => {
    for (const locale of ["en", "pt-BR", "es"] as const) {
      await seedLocale(page, locale);
      await page.goto("/");
      await expect(page.getByTestId("app-sidebar")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("command-palette-trigger")).toBeVisible();
      await expect(page.getByTestId("workspace-compose")).toBeVisible();
      await expect(page.locator("body")).not.toContainText("ide.");
    }
  });

  test("Settings screens stay reachable from the rail", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await page.getByTestId("sidebar-nav-settings").click();
    await expect(page).toHaveURL(/\/settings/);
    await page.getByRole("button", { name: "General" }).click();
    await page.getByTestId("settings-nav-devices").click();
    await expect(page.getByRole("heading", { name: "Devices & notifications" })).toBeVisible();
    await page.goto("/settings?scope=project&section=stageHooks");
    await expect(page.getByRole("heading", { name: "Settings", exact: true })).toBeVisible();
  });
});
