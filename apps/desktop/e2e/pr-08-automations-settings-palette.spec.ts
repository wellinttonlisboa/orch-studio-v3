import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, pickEntityPickerOption, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("PR-08 automations, settings refactor, command palette", () => {
  test("automations scheduled routine CRUD and run", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/automations");
    await expect(page.getByTestId("automations-feature")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("automations-scope-switcher").getByRole("button", { name: /global/i }).click();
    await page.getByTestId("automations-tab-routines").click();

    const routineName = `E2E Routine ${Date.now()}`;
    await page.getByTestId("automations-routine-name").fill(routineName);
    await page.getByTestId("automations-routine-cron").fill("@every 1h");
    await page.getByTestId("automations-routine-save").click();
    await expect(page.getByText(routineName)).toBeVisible({ timeout: 10_000 });

    const row = page.locator("[data-testid^='automations-scheduled-routine-']").filter({
      hasText: routineName,
    });
    await expect(row).toBeVisible();
    const testId = await row.getAttribute("data-testid");
    const routineId = testId?.replace("automations-scheduled-routine-", "") ?? "";
    expect(routineId).toBeTruthy();

    await page.getByTestId(`automations-routine-run-${routineId}`).click();
    await page.getByTestId("automations-tab-runs").click();
    await expect(page.locator("[data-testid^='automations-run-']").first()).toBeVisible({
      timeout: 15_000,
    });

    await page.getByTestId("automations-tab-routines").click();
    await page.getByTestId(`automations-routine-delete-${routineId}`).click();
    await expect(page.getByText(routineName)).toHaveCount(0, { timeout: 10_000 });
  });

  test("event trigger CRUD", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/automations");
    await page.getByTestId("automations-scope-switcher").getByRole("button", { name: /global/i }).click();

    const triggerName = `E2E Trigger ${Date.now()}`;
    await page.getByTestId("automations-event-trigger-name").fill(triggerName);
    await pickEntityPickerOption(page, "automations-event-kind-picker", "Card stage changed");
    await page.getByTestId("automations-event-trigger-save").click();
    await expect(page.getByText(triggerName)).toBeVisible({ timeout: 10_000 });

    const row = page.locator("[data-testid^='automations-event-trigger-']").filter({
      hasText: triggerName,
    });
    const testId = await row.getAttribute("data-testid");
    const triggerId = testId?.replace("automations-event-trigger-", "") ?? "";
    await page.getByTestId(`automations-event-trigger-delete-${triggerId}`).click();
    await expect(page.getByText(triggerName)).toHaveCount(0, { timeout: 10_000 });
  });

  test("settings search and support bundle export", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/settings");
    await expect(page.getByTestId("settings-feature")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("settings-search").fill("observability");
    await page.getByTestId("settings-search-results").getByRole("link").first().click();
    await expect(page.getByTestId("settings-observability")).toBeVisible();
    await expect(page.getByTestId("settings-observability-disk-usage")).toBeVisible({
      timeout: 15_000,
    });

    const downloadPromise = page.waitForEvent("download", { timeout: 20_000 }).catch(() => null);
    await page.getByTestId("settings-observability-export").click();
    const download = await downloadPromise;
    expect(download?.suggestedFilename() ?? "").toMatch(/code-studio-support-bundle/);
  });

  test("command palette Ctrl+K and Ctrl+P", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });

    await page.keyboard.press("Control+K");
    await expect(page.getByTestId("command-palette-dialog")).toBeVisible();
    await expect(page.getByTestId("command-palette-input")).toBeVisible();
    await page.keyboard.press("Escape");

    await page.keyboard.press("Control+P");
    await expect(page.getByTestId("command-palette-dialog")).toBeVisible();
    await expect(page.getByTestId("command-palette-item-nav-projects")).toBeVisible();
  });
});