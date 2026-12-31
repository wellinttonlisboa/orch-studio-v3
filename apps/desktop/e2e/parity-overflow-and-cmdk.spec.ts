import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

const OVERFLOW = [
  ["home", "/"],
  ["issues", "/issues"],
  ["changes", "/changes"],
  ["mergeRequests", "/merge-requests"],
  ["journal", "/journal"],
  ["usage", "/usage"],
  ["skills", "/skills"],
  ["registry", "/registry"],
  ["quality", "/quality"],
  ["projects", "/projects"],
  ["sprints", "/sprints"],
  ["agents", "/agents"],
  ["sessions", "/sessions"],
  ["mcp", "/mcp"],
  ["vault", "/vault"],
  ["automations", "/automations"],
  ["doctor", "/doctor"],
] as const;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("parity overflow and command palette", () => {
  test("every screen that left the rail stays reachable from overflow and ⌘K", async ({
    page,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/");

    await expect(page.getByTestId("sidebar-nav-knowledge")).toBeVisible();
    await expect(page.getByTestId("sidebar-nav-board")).toBeVisible();
    await expect(page.getByTestId("sidebar-nav-missionControl")).toBeVisible();

    for (const [id, path] of OVERFLOW) {
      await page.getByTestId("sidebar-more-trigger").click();
      await page.getByTestId(`sidebar-more-link-${id}`).click();
      await expect(page).toHaveURL(new RegExp(`${path.replace("/", "\\/")}$`));
    }

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-initiatives").click();
    await expect(page).toHaveURL(/\/initiatives$/);

    await page.getByTestId("command-palette-trigger").click();
    await expect(page.getByTestId("command-palette-item-nav-registry")).toBeVisible();
    await page.getByTestId("command-palette-input").fill("Initiatives");
    await expect(page.getByTestId("command-palette-item-nav-initiatives")).toBeVisible();
    await page.getByTestId("command-palette-input").fill("Agents");
    await page.getByTestId("command-palette-item-nav-agents").click();
    await expect(page).toHaveURL(/\/agents$/);

    await expect(page.getByTestId("project-picker")).toHaveCount(0);
    await expect(page.getByTestId("run-action")).toHaveCount(0);
    await expect(page.getByRole("contentinfo").getByTestId("usage-popover")).toBeVisible();
    await expect(page.getByTestId("attention-popover-trigger")).toBeVisible();
    await expect(page.getByRole("contentinfo").getByTestId("terminal-toggle")).toBeVisible();

    await page.getByTestId("sidebar-more-trigger").click();
    await page.getByTestId("sidebar-more-link-usage").click();
    await expect(page).toHaveURL(/\/usage$/);

    await page.getByTestId("command-palette-trigger").click();
    await page.getByTestId("command-palette-input").fill("Switch project");
    await expect(page.getByTestId("command-palette-item-switch-project")).toBeVisible();
    await page.keyboard.press("Escape");

    await page.getByTestId("command-palette-trigger").click();
    await page.getByTestId("command-palette-input").fill("New terminal");
    await expect(page.getByTestId("command-palette-item-new-terminal")).toBeVisible();
    await page.keyboard.press("Escape");

    await page.getByTestId("command-palette-trigger").click();
    await page.getByTestId("command-palette-input").fill("New action");
    await expect(page.getByTestId("command-palette-item-run-action")).toBeVisible();
    await page.keyboard.press("Escape");

    await expect(page.getByTestId("needs-you-rail")).toBeVisible();
  });

  test("legacy routes still open and never 404", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    for (const path of ["/changes", "/git", "/knowledge", "/registry", "/initiatives", "/vault"]) {
      const response = await page.goto(path);
      expect(response?.ok() ?? true).toBeTruthy();
      await expect(page.getByText("Not Found")).toHaveCount(0);
    }
  });
});
