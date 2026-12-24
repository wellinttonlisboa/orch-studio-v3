import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  const health = await request.get(`${env.apiUrl}/api/health`);
  expect(health.ok()).toBeTruthy();
});

test.describe("Sidebar and feature scope (PR3)", () => {
  test("toggles rail mode and collapses a sidebar group", async ({ page }) => {
    await seedEnglishUi(page, null);
    await page.goto("/");
    const sidebar = page.getByTestId("app-sidebar");
    await expect(sidebar).toBeVisible();
    await page.getByTestId("sidebar-mode-toggle").click();
    expect(await page.evaluate(() => localStorage.getItem("orch-studio-ui"))).toContain("rail");
    await page.getByTestId("sidebar-mode-toggle").click();
    await page.getByTestId("sidebar-group-toggle-engineering").click();
    await expect(page.getByTestId("sidebar-nav-skills")).not.toBeVisible();
    await page.getByTestId("sidebar-group-toggle-engineering").click();
    await expect(page.getByTestId("sidebar-nav-skills")).toBeVisible();
  });

  test("hides a nav item and restores it from More", async ({ page }) => {
    await seedEnglishUi(page, null);
    await page.goto("/");
    await page.getByTestId("sidebar-customize-open").click();
    await expect(page.getByTestId("sidebar-customize-dialog")).toBeVisible();
    await page.getByTestId("sidebar-customize-knowledge").click();
    await page.getByTestId("sidebar-customize-cancel").click();
    await expect(page.getByTestId("sidebar-nav-knowledge")).not.toBeVisible();
    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-knowledge").click();
    await expect(page).toHaveURL(/\/knowledge$/);
  });

  test("switches Project and Global scope on Skills without an active project", async ({ page }) => {
    await seedEnglishUi(page, null);
    await page.goto("/skills");
    await expect(page.getByTestId("skills-scope-switcher-global")).toBeVisible();
    await expect(page.getByTestId("skills-feature-title")).toBeVisible();
    await page.getByTestId("skills-scope-switcher-global").click();
    await expect(page.getByTestId("skills-catalog-search")).toBeVisible();
  });

  test("Quality and Terminal expose global scope controls", async ({ page }) => {
    await seedEnglishUi(page, null);
    await page.goto("/quality");
    await expect(page.getByTestId("quality-scope-switcher-global")).toBeVisible();
    await page.goto("/terminal");
    await expect(page.getByTestId("terminal-workspace")).toBeVisible();
    await expect(page.getByTestId("terminal-scope-switcher-global")).toBeVisible();
    await page.getByTestId("terminal-scope-switcher-global").click();
    await expect(page.getByTestId("terminal-new")).toBeVisible();
  });
});