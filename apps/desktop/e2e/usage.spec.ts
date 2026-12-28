import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("usage", () => {
  test("the screen opens from the button of the top bar", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await page.getByTestId("usage-popover").click();
    await page.getByTestId("usage-popover-content").getByRole("link", { name: "Open usage" }).click();
    await expect(page.getByTestId("usage")).toBeVisible({ timeout: 15_000 });
    await expect(
      page.getByTestId("usage-chart").or(page.getByTestId("usage-empty")),
    ).toBeVisible({ timeout: 10_000 });
    await page.getByTestId("usage-period-24h").click();
    await page.getByTestId("usage-scope-all").click();
    await expect(page.getByTestId("cli-history-notice")).toBeVisible();
    await page.getByTestId("usage-view-limits").click();
    await expect(page.getByTestId("plan-limits")).toBeVisible();
    await expect(page.getByTestId("usage-period")).toHaveCount(0);
  });

  test("journal telemetry filters & privacy toggle", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/journal");
    await expect(page.getByTestId("journal-view")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("journal-filter-agent-profile")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("journal-filter-stage")).toBeVisible();
    await expect(page.getByTestId("journal-redact-vault-secrets")).toBeVisible();
  });

  test("settings of the usage", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/settings?scope=general");
    await page.getByTestId("settings-nav-usage").click();
    await expect(page.getByTestId("settings-usage-quotas")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("settings-redact-vault-secrets")).toBeVisible();
    await expect(page.getByTestId("settings-quota-polling-enabled")).toBeVisible();
    await expect(page.getByTestId("settings-cli-history")).toBeVisible();
  });
});