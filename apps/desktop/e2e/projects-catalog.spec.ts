import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;

async function isOrchServerReady(
  request: import("@playwright/test").APIRequestContext,
  apiUrl: string,
  projectId: string,
): Promise<boolean> {
  try {
    const health = await request.get(`${apiUrl}/api/health`);
    const projects = await request.get(`${apiUrl}/api/projects`);
    if (!health.ok() || !projects.ok()) {
      return false;
    }
    const list = (await projects.json()) as { id: string }[];
    return list.some((project) => project.id === projectId);
  } catch {
    return false;
  }
}

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  for (let attempt = 0; attempt < 120; attempt += 1) {
    if (await isOrchServerReady(request, env.apiUrl, env.projectId)) {
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("orch-server E2E seed did not become ready in time");
});

test.describe("Projects catalog", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page);
    await page.goto("/projects");
    await expect(page.getByTestId("projects-catalog-search")).toBeVisible({ timeout: 20_000 });
  });

  test("switches view modes", async ({ page }) => {
    await page.getByTestId("view-mode-list").click();
    await expect(page.getByTestId("projects-catalog-window")).toBeVisible();
    await page.getByTestId("view-mode-compact").click();
    await expect(page.getByTestId("projects-catalog-window")).toBeVisible();
    await page.getByTestId("view-mode-cards").click();
    await expect(page.getByTestId("projects-catalog-window")).toBeVisible();
  });

  test("filters projects with search", async ({ page }) => {
    await page.getByTestId("projects-catalog-search").fill(env.projectId);
    await expect(page.getByTestId("projects-catalog-filtered-total")).toHaveText("1");
    await expect(page.getByTestId("catalog-window-count")).toHaveText("1");
    await expect(page.getByTestId("projects-catalog-count")).toContainText(/\b1\b/);
  });

  test("toggles favorite on a project", async ({ page }) => {
    await page.getByTestId("projects-catalog-search").fill("E2E Sample");
    const favoriteButton = page.getByTestId("catalog-favorite-toggle").first();
    await favoriteButton.click();
    await favoriteButton.click();
  });

  test("opens clone from GitHub dialog", async ({ page }) => {
    await page.getByTestId("projects-clone-open").click();
    await expect(page.getByTestId("clone-github-repo")).toBeVisible();
    await page.getByTestId("clone-github-cancel").click();
    await expect(page.getByTestId("clone-github-repo")).not.toBeVisible();
  });
});