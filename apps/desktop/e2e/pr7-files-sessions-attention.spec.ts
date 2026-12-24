import { expect, test } from "@playwright/test";
import { loadE2EEnv } from "./env";
import { ensureEnglishUi, seedEnglishUi } from "./helpers";

const env = loadE2EEnv();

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
    expect(attention.ok()).toBeTruthy();

    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
    await page.getByTestId("attention-popover-trigger").click();
    await expect(page.getByTestId("attention-popover")).toBeVisible();
    const openButtons = page.getByTestId("attention-item-open");
    if ((await openButtons.count()) > 0) {
      await openButtons.first().click();
      await expect(page).toHaveURL(/\/board\//);
    }
  });
});