import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("PR-07 provider usage, telemetry & privacy", () => {
  test("overview spend & usage chart range toggle", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await expect(page.getByTestId("home-overview")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("spend-usage-chart").or(page.getByTestId("spend-usage-empty"))).toBeVisible(
      { timeout: 10_000 },
    );
    await page.getByTestId("spend-usage-range-14d").click();
    await page.getByTestId("spend-usage-range-30d").click();
    await page.getByTestId("spend-usage-range-7d").click();
  });

  test("top bar usage & quotas popover", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await page.getByTestId("usage-quotas-popover").click();
    const popover = page.getByTestId("usage-quotas-popover-content");
    await expect(popover).toBeVisible();
    await expect(popover.getByText("Usage & quotas", { exact: true })).toBeVisible();
    await expect(
      popover.getByRole("link", { name: "Settings → Usage & Quotas" }),
    ).toBeVisible();
  });

  test("journal telemetry filters & privacy toggle", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/terminal");
    await page.getByTestId("terminal-tab-journal").click();
    await expect(page.getByTestId("journal-view")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("journal-filter-agent-profile")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("journal-filter-stage")).toBeVisible();
    await expect(page.getByTestId("journal-redact-vault-secrets")).toBeVisible();
  });

  test("settings usage & quotas section", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/settings");
    await page.getByTestId("settings-nav-usageQuotas").click();
    await expect(page.getByTestId("settings-usage-quotas")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("settings-redact-vault-secrets")).toBeVisible();
    await expect(page.getByTestId("settings-quota-polling-enabled")).toBeVisible();
  });
});