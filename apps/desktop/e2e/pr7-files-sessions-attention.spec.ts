import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { ensureEnglishUi, ensureServerEnglishSettings, seedEnglishUi } from "./helpers";

let env: E2EEnv;

async function isServerReady(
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
    if (await isServerReady(request, env.apiUrl, env.projectId)) {
      await ensureServerEnglishSettings(request, env.apiUrl);
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("code-server E2E seed did not become ready in time");
});

test.beforeEach(async ({ page }) => {
  await seedEnglishUi(page, env.projectId);
});

test.describe("PR7 files, sessions, and attention", () => {
  test("changes files tab lists worktree and previews a file", async ({ page, request }) => {
    const files = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/files?root_relative=`,
    );
    expect(files.ok()).toBeTruthy();

    await page.goto("/changes");
    await ensureEnglishUi(page, env.projectId);
    await page.getByTestId("changes-tab-files").click();
    await expect(page.getByTestId("project-files-tree")).toBeVisible({ timeout: 15_000 });

    const firstFile = page.getByTestId("project-files-tree").locator("button").filter({
      has: page.locator("svg.lucide-file"),
    });
    if ((await firstFile.count()) > 0) {
      await firstFile.first().click();
      await expect(page.getByTestId("project-file-viewer")).toBeVisible();
    }
  });

  test("creates an agent session over the API", async ({ request }) => {
    const agents = await request.get(`${env.apiUrl}/api/agents/detected`);
    expect(agents.ok()).toBeTruthy();
    const snapshot = (await agents.json()) as { agents: { kind: string; installed: boolean }[] };
    const provider =
      snapshot.agents.find((agent) => agent.installed)?.kind ??
      snapshot.agents[0]?.kind ??
      "mock";

    const created = await request.post(
      `${env.apiUrl}/api/projects/${env.projectId}/agent-sessions`,
      {
        data: { title: `E2E session ${Date.now()}`, provider_slug: provider },
      },
    );
    expect(created.ok()).toBeTruthy();
    const body = (await created.json()) as { id: string; title: string };
    expect(body.id.length).toBeGreaterThan(0);
    expect(body.title).toContain("E2E session");
  });

  test("attention popover opens project queue", async ({ page, request }) => {
    const attention = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/attention`,
    );
    expect(attention.status(), await attention.text()).toBe(200);

    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
    await page.getByTestId("attention-popover-trigger").click();
    await expect(page.getByTestId("attention-popover")).toBeVisible();
    const openButtons = page.getByTestId("attention-item-open");
    if ((await openButtons.count()) > 0) {
      await openButtons.first().click();
      // A card, or a routine that failed: this computer may have no agent.
      await expect(page).toHaveURL(/\/(board\/|automations)/);
    }
  });
});