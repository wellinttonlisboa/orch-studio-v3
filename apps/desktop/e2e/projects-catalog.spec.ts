import { expect, test } from "@playwright/test";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadE2EEnv, type E2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

let env: E2EEnv;
/** The filters only show when there is more than one project. */
const SECOND = "e2e_second";
let secondFolder = "";

async function isServerReady(
  request: import("@playwright/test").APIRequestContext,
  apiUrl: string,
  projectId: string,
): Promise<boolean> {
  try {
    const health = await request.get(`${apiUrl}/api/health`);
    const hub = await request.get(`${apiUrl}/api/hub`);
    if (!health.ok() || !hub.ok()) {
      return false;
    }
    const list = (await hub.json()) as { id: string }[];
    return list.some((project) => project.id === projectId);
  } catch {
    return false;
  }
}

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  for (let attempt = 0; attempt < 120; attempt += 1) {
    if (await isServerReady(request, env.apiUrl, env.projectId)) {
      secondFolder = await mkdtemp(join(tmpdir(), "code-studio-e2e-"));
      const added = await request.post(`${env.apiUrl}/api/projects`, {
        data: { path: secondFolder, display_name: "Second", id: SECOND },
      });
      expect(added.ok()).toBe(true);
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("code-server E2E seed did not become ready in time");
});

test.afterAll(async ({ request }) => {
  await request.delete(`${env.apiUrl}/api/projects/${SECOND}`);
  await rm(secondFolder, { recursive: true, force: true });
});

test.describe("Projects hub", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page);
    await page.goto("/projects");
    await expect(page.getByTestId("projects-catalog-search")).toBeVisible({ timeout: 20_000 });
  });

  test("switches view modes", async ({ page }) => {
    await page.getByTestId("view-mode-list").click();
    await expect(page.getByTestId("projects-catalog-window")).toBeVisible();
    await page.getByTestId("view-mode-cards").click();
    await expect(page.getByTestId("hub-project-card").first()).toBeVisible();
  });

  test("filters projects with search", async ({ page }) => {
    await page.getByTestId("projects-catalog-search").fill("E2E Sample");
    await expect(page.getByTestId("projects-catalog-count")).toHaveText("1 of 2");
  });

  test("opens clone from GitHub dialog", async ({ page }) => {
    await page.getByTestId("projects-add").click();
    await page.getByTestId("projects-add-clone").click();
    await expect(page.getByTestId("add-project-repository")).toBeVisible();
    await page.getByTestId("add-project-cancel").click();
    await expect(page.getByTestId("add-project-repository")).not.toBeVisible();
  });
});