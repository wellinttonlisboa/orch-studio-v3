import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, pickEntityPickerOption, seedEnglishUi } from "./helpers";

let env: E2EEnv;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("PR-06 verification gates & stage hooks UI", () => {
  test("quality verification gate CRUD", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/quality");
    await expect(page.getByTestId("quality-scope-switcher")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("quality-scope-switcher").getByRole("button", { name: /project/i }).click();
    await expect(page.getByTestId("quality-verification-gates")).toBeVisible({ timeout: 10_000 });

    const gateName = `E2E Gate ${Date.now()}`;
    await page.getByTestId("quality-verification-gate-name").fill(gateName);
    await page.getByTestId("quality-verification-gate-command").fill("echo e2e-verification");
    await page.getByTestId("quality-verification-gate-save").click();
    await expect(page.getByTestId("quality-verification-gates").getByText(gateName)).toBeVisible({
      timeout: 10_000,
    });

    const gateRow = page.locator("[data-testid^='quality-verification-gate-gate-']").filter({
      hasText: gateName,
    });
    await expect(gateRow).toBeVisible();
    const testId = await gateRow.getAttribute("data-testid");
    const gateId = testId?.replace("quality-verification-gate-", "") ?? "";
    expect(gateId).toBeTruthy();

    await page.getByTestId(`quality-verification-gate-delete-${gateId}`).click();
    await expect(page.getByText(gateName)).toHaveCount(0, { timeout: 10_000 });
  });

  test("run verification gate from card workbench", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });

    const title = `E2E PR-06 ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();

    await page.goto("/quality");
    await page.getByTestId("quality-scope-switcher").getByRole("button", { name: /project/i }).click();
    await expect(page.getByTestId("quality-verification-gates")).toBeVisible({ timeout: 10_000 });
    await pickEntityPickerOption(page, "quality-verification-stage-picker", "Refine");
    const runGateName = `Run Gate ${Date.now()}`;
    await page.getByTestId("quality-verification-gate-name").fill(runGateName);
    await page.getByTestId("quality-verification-gate-command").fill("echo run");
    await page.getByTestId("quality-verification-gate-save").click();
    await expect(page.getByText(runGateName)).toBeVisible({ timeout: 10_000 });

    await page.goto(`/board/${cardId}`);
    await page.getByTestId("card-bottom-tab-checks").click();
    await expect(page.getByTestId("card-journey-verification")).toBeVisible({ timeout: 20_000 });
    const runButton = page.locator("[data-testid^='card-verification-gate-run-']").first();
    await expect(runButton).toBeVisible({ timeout: 10_000 });
    await runButton.click();
    await expect(page.locator("[data-testid^='card-verification-run-']").first()).toBeVisible({
      timeout: 15_000,
    });
    await expect(page.getByText("Passed").first()).toBeVisible();
  });

  test("settings stage hooks CRUD", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/settings");
    await page.getByTestId("settings-nav-stageHooks").click();
    await expect(page.getByTestId("settings-stage-hooks")).toBeVisible({ timeout: 15_000 });

    const hookName = `E2E Hook ${Date.now()}`;
    await page.getByTestId("settings-stage-hook-name").fill(hookName);
    await page.getByTestId("settings-stage-hook-command").fill("echo hook");
    await page.getByTestId("settings-stage-hook-save").click();
    await expect(page.getByText(hookName)).toBeVisible({ timeout: 10_000 });

    const hookRow = page.locator("[data-testid^='settings-stage-hook-hook-']").filter({
      hasText: hookName,
    });
    const testId = await hookRow.getAttribute("data-testid");
    const hookId = testId?.replace("settings-stage-hook-", "") ?? "";
    expect(hookId).toBeTruthy();

    await page.getByTestId(`settings-stage-hook-delete-${hookId}`).click();
    await expect(page.getByText(hookName)).toHaveCount(0, { timeout: 10_000 });
  });
});