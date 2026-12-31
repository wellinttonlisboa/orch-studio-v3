import { execFileSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi, createBoardCard } from "./helpers";

let env: E2EEnv;
const projectDir = path.join(path.dirname(fileURLToPath(import.meta.url)), ".data/sample-project");

function setSampleOrigin(url: string) {
  try {
    execFileSync("git", ["-C", projectDir, "remote", "set-url", "origin", url]);
  } catch {
    execFileSync("git", ["-C", projectDir, "remote", "add", "origin", url]);
  }
}

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("PR-05 worktree policy UI", () => {
  test("card workbench git header and assisted exit panel", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });

    const title = `E2E PR-05 ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();

    // Assisted exit is the path for a project that does not live in GitLab.
    setSampleOrigin("https://github.com/e2e/sample.git");
    try {
      await page.goto(`/board/${cardId}`);
      await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
      await expect(page.getByTestId("card-workbench-git-header")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("card-workbench-base-branch")).toBeVisible();
      await expect(page.getByTestId("card-workbench-worktree-status")).toBeVisible();
      await expect(page.getByTestId("card-workbench-assisted-exit")).toBeVisible();
      await expect(page.getByText(/Pull request target:/)).toBeVisible();
    } finally {
      setSampleOrigin("https://gitlab.com/e2e/sample.git");
    }
  });

  test("settings additional roots and changes workspace roots tab", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/settings");
    await page.getByTestId("settings-nav-folders").click();
    await expect(page.getByTestId("settings-additional-roots")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("settings-additional-root-add")).toBeVisible();

    await page.goto("/changes");
    await page.getByTestId("changes-tab-roots").click();
    await expect(page.getByTestId("changes-workspace-roots")).toBeVisible({ timeout: 10_000 });
  });

  test("board create shows optional base branch picker", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.getByTestId("board-new-card").click();
    await expect(page.getByTestId("board-new-card-base-branch")).toBeVisible({ timeout: 15_000 });
  });
});