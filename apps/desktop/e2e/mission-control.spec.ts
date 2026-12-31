import { mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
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
  test("the activity stream resumes and Mission Control stays live", async ({ page }) => {
    const stream = await fetch(`${env.apiUrl}/api/events/activity?after=0`);
    expect(stream.ok).toBeTruthy();
    expect(stream.headers.get("content-type") ?? "").toContain("text/event-stream");
    await stream.body?.cancel();
    await seedEnglishUi(page, null);
    await page.goto("/mission-control");
    await expect(page.getByTestId("mission-control")).toBeVisible();
    await expect(page.getByText("Every project, live")).toBeVisible();
  });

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
    await page.getByTestId("mission-control").getByRole("button", { name: /New request/ }).click();
    await expect(page.getByTestId("new-request")).toBeVisible();
    await expect(page.getByText("Dispatch work to any project without leaving Mission Control")).toBeVisible();
    await expect(page.getByText("What should the agent do?")).toBeVisible();
  });

  test("dispatches a chat, a card, and a quick task", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/mission-control");
    await page.getByTestId("mission-control").getByRole("button", { name: /New request/ }).click();
    await expect(page.getByTestId("new-request")).toBeVisible();
    await page.getByLabel("Ask anything…").fill("Explain the sample project");
    await expect(page.getByRole("button", { name: "Send" })).toBeEnabled();
    await page.getByRole("button", { name: "Send" }).click();
    await expect(page.getByTestId("run-peek")).toBeVisible();
    await expect(page.getByTestId("peek-status")).toHaveText("Finished", { timeout: 15_000 });
    await page.getByRole("button", { name: "Close preview" }).click();

    await page.getByTestId("mission-control").getByRole("button", { name: /New request/ }).click();
    await page.getByLabel("Ask anything…").fill("Add a health note");
    await page.getByLabel("Work type").click();
    await page.getByRole("button", { name: /^Card/ }).click();
    await expect(page.getByRole("button", { name: "Send" })).toBeEnabled();
    await page.getByRole("button", { name: "Send" }).click();
    await expect(page.getByTestId("request-card-created")).toContainText("Card created in");
    await page.getByRole("button", { name: "Close" }).click();
    await expect(page.getByTestId("new-request")).toBeHidden();

    await page.getByTestId("mission-control").getByRole("button", { name: /New request/ }).click();
    await page.getByLabel("Ask anything…").fill("List the files in this folder");
    await page.getByLabel("Work type").click();
    await page.getByRole("button", { name: /^Quick task/ }).click();
    await expect(page.getByRole("button", { name: "Send" })).toBeEnabled();
    await page.getByRole("button", { name: "Send" }).click();
    await expect(page.getByTestId("run-peek")).toBeVisible();
  });

  test("Chat without a commit stays in the composer with the explanation", async ({
    page,
    request,
  }) => {
    const folder = path.join(tmpdir(), `mission-chat-${Date.now()}`);
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, "README.md"), "# No commit\n");
    const created = await request.post(`${env.apiUrl}/api/projects`, {
      data: { path: folder, display_name: "No Commit" },
    });
    expect(created.ok()).toBeTruthy();
    const bare = (await created.json()) as { id: string };

    try {
      await seedEnglishUi(page, env.projectId);
      await page.goto("/mission-control");
      await page.getByTestId(`mission-request-${bare.id}`).click();
      await expect(page.getByTestId("new-request")).toBeVisible();
      await page.getByLabel("Ask anything…").fill("Explain this folder");
      await expect(page.getByTestId("request-chat-needs-commit")).toBeVisible();
      await expect(page.getByRole("button", { name: "Send" })).toBeDisabled();
      await expect(page.getByLabel("Ask anything…")).toHaveValue("Explain this folder");
    } finally {
      await request.delete(`${env.apiUrl}/api/projects/${bare.id}`);
    }
  });

  test("Open board switches to that project and opens its board", async ({ page, request }) => {
    const folder = path.join(tmpdir(), `mission-board-${Date.now()}`);
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, "README.md"), "# Other project\n");
    const created = await request.post(`${env.apiUrl}/api/projects`, {
      data: { path: folder, display_name: "Board Target" },
    });
    expect(created.ok()).toBeTruthy();
    const other = (await created.json()) as { id: string };

    try {
      await seedEnglishUi(page, env.projectId);
      await page.goto("/mission-control");
      await expect(page.getByTestId("mission-projects")).toBeVisible();
      await page.getByTestId(`mission-open-board-${other.id}`).click();
      await expect(page).toHaveURL(/\/board\/?$/);
      const sidebar = page.getByTestId("workspace-sidebar");
      await expect(sidebar).not.toContainText("Loading…", { timeout: 15_000 });
      const scroller = sidebar.locator(".overflow-auto").first();
      for (let attempt = 0; attempt < 40; attempt += 1) {
        if ((await sidebar.innerText()).includes("Board Target")) {
          break;
        }
        await scroller.evaluate((node) => {
          node.scrollTop += 240;
        });
      }
      await expect(sidebar).toContainText("Board Target");
    } finally {
      await request.delete(`${env.apiUrl}/api/projects/${other.id}`);
    }
  });
});
