import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("IDE stacked panel integration", () => {
  test("Mission Control, Needs you, Registry, and Initiatives open as pages without tabs", async ({
    page,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);

    await page.getByTestId("sidebar-nav-missionControl").click();
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("ide-tab-strip")).toHaveCount(0);
    await expect(page.getByTestId("mission-control")).toBeVisible();

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-needsYou").click();
    await expect(page).toHaveURL(/\/needs-you$/);

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-registry").click();
    await expect(page).toHaveURL(/\/registry$/);
    await expect(page.getByTestId("ide-tab-strip")).toHaveCount(0);

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-initiatives").click();
    await expect(page).toHaveURL(/\/initiatives$/);
    await expect(page.getByTestId("initiatives-page").or(page.getByTestId("initiatives-empty"))).toBeVisible();
  });

  test("legacy routes stay inside the shell and the open panel restores after reload", async ({
    page,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/registry");
    await expect(page.getByTestId("app-sidebar")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("ide-tab-strip")).toHaveCount(0);

    await page.goto("/needs-you");
    await expect(page.getByTestId("needs-you-page").or(page.getByTestId("needs-you-empty"))).toBeVisible();

    await page.goto("/mission-control");
    await expect(page.getByTestId("mission-control")).toBeVisible();
    await page.reload();
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("mission-control")).toBeVisible();

    await page.evaluate(() => {
      window.sessionStorage.removeItem("code-studio-shell-boot");
    });
    await page.goto("/");
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("mission-control")).toBeVisible();
  });

  test("empty Needs you uses the shared empty-state pattern", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.route("**/api/projects", async (route) => {
      if (route.request().method() === "GET") {
        await route.fulfill({ json: [] });
        return;
      }
      await route.continue();
    });
    await page.goto("/needs-you");
    await expect(page.getByTestId("needs-you-empty")).toBeVisible({ timeout: 15_000 });
  });
});
