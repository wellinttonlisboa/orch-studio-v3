import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("IDE tab integration", () => {
  test("Mission Control, Needs you, Registry, and Initiatives open as editor tabs", async ({
    page,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);

    await page.getByTestId("sidebar-nav-missionControl").click();
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("ide-tab-missionControl")).toBeVisible();
    await expect(page.getByTestId("mission-control")).toBeVisible();

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-needsYou").click();
    await expect(page).toHaveURL(/\/needs-you$/);
    await expect(page.getByTestId("ide-tab-needsYou")).toBeVisible();

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-registry").click();
    await expect(page).toHaveURL(/\/registry$/);
    await expect(page.getByTestId("ide-tab-registry")).toBeVisible();

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-initiatives").click();
    await expect(page).toHaveURL(/\/initiatives$/);
    await expect(page.getByTestId("ide-tab-initiatives")).toBeVisible();
    await expect(page.getByTestId("initiatives-page").or(page.getByTestId("initiatives-empty"))).toBeVisible();
  });

  test("legacy routes stay inside the tabbed shell and tabs restore after reload", async ({
    page,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/registry");
    await expect(page.getByTestId("app-sidebar")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("ide-tab-registry")).toBeVisible();

    await page.goto("/needs-you");
    await expect(page.getByTestId("ide-tab-needsYou")).toBeVisible();

    await page.goto("/mission-control");
    await expect(page.getByTestId("ide-tab-missionControl")).toBeVisible();
    await page.reload();
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("ide-tab-missionControl")).toBeVisible();
    await expect(page.getByTestId("ide-tab-registry")).toBeVisible();

    await page.evaluate(() => {
      window.sessionStorage.removeItem("code-studio-shell-boot");
    });
    await page.goto("/");
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("ide-tab-missionControl")).toBeVisible();
    await expect(page.getByTestId("ide-tab-registry")).toBeVisible();
  });

  test("empty Needs you uses the solid empty-state pattern", async ({ page }) => {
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
