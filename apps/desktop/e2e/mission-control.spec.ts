import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  const health = await request.get(`${env.apiUrl}/api/health`);
  expect(health.ok()).toBeTruthy();
});

test.describe("Mission Control", () => {
  test("opens from the rail and shows every project live", async ({ page }) => {
    await seedEnglishUi(page, null);
    await page.goto("/");
    await page.getByTestId("sidebar-nav-missionControl").click();
    await expect(page).toHaveURL(/\/mission-control$/);
    await expect(page.getByTestId("mission-control")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Mission Control" })).toBeVisible();
    await expect(page.getByText("Every project, live")).toBeVisible();
    await expect(page.getByRole("tab", { name: /^All/ })).toBeVisible();
    await expect(page.getByRole("tab", { name: /^Needs you/ })).toBeVisible();
    await page.getByRole("button", { name: /New request/ }).click();
    await expect(page.getByTestId("new-request")).toBeVisible();
    await expect(page.getByText("Dispatch work to any project without leaving Mission Control")).toBeVisible();
  });
});
