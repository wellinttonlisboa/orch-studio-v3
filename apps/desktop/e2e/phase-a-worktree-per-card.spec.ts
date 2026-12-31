import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi, createBoardCard } from "./helpers";

let env: E2EEnv;
const desktopRoot = path.dirname(fileURLToPath(import.meta.url));
const projectDir = path.join(desktopRoot, ".data/sample-project");

function git(folder: string, args: string[]) {
  execFileSync("git", ["-c", "user.name=e2e", "-c", "user.email=e2e@code-studio.test", ...args], {
    cwd: folder,
  });
}

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("Phase A worktree per card", () => {
  test("creating a card makes its worktree", async ({ page, request }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("board-new-card").click();
    await expect(page.getByTestId("board-worktree-on-create")).toContainText(
      "Worktree on create: ON",
    );
    await page.keyboard.press("Escape");

    const title = `E2E Phase A create ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    await expect(card.getByTestId("kanban-card-branch")).toBeVisible({ timeout: 10_000 });
    await expect(card.getByTestId("kanban-card-diff")).toBeVisible();
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();

    const status = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/worktree`,
    );
    expect(status.ok()).toBeTruthy();
    const body = (await status.json()) as { exists: boolean; path: string; branch: string };
    expect(body.exists).toBe(true);
    expect(body.path.startsWith(".code/worktrees/card-")).toBe(true);
    expect(body.branch.startsWith("card/")).toBe(true);
  });

  test("a card created while the board is still loading appears with its branch", async ({
    page,
  }) => {
    let heldProjection = false;
    let heldStatuses = false;
    await page.route("**/api/projects/*/board/projection**", async (route) => {
      if (!heldProjection) {
        heldProjection = true;
        const response = await route.fetch();
        await new Promise((resolve) => setTimeout(resolve, 2_000));
        try {
          await route.fulfill({ response });
        } catch {
          // The first load may already have been cancelled after the card was created.
        }
        return;
      }
      await route.continue();
    });
    await page.route("**/api/projects/*/card-worktrees**", async (route) => {
      if (!heldStatuses) {
        heldStatuses = true;
        const response = await route.fetch();
        await new Promise((resolve) => setTimeout(resolve, 2_000));
        try {
          await route.fulfill({ response });
        } catch {
          // The first load may already have been cancelled after the card was created.
        }
        return;
      }
      await route.continue();
    });

    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });

    const title = `E2E Phase A loading ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    await expect(card.getByTestId("kanban-card-branch")).toBeVisible({ timeout: 10_000 });
    await expect(card.getByTestId("kanban-card-diff")).toBeVisible();
  });

  test("a merged card asks before the worktree is removed", async ({ page, request }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });

    const title = `E2E Phase A merge ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();

    const status = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/worktree`,
    );
    const body = (await status.json()) as { path: string; branch: string };
    const worktree = path.join(projectDir, body.path);
    execFileSync("bash", ["-lc", `echo merged-${Date.now()} > merged.txt`], { cwd: worktree });
    git(worktree, ["add", "merged.txt"]);
    git(worktree, ["commit", "-m", "merged"]);
    git(projectDir, ["merge", "--no-ff", "-m", "merge card", body.branch]);

    await page.reload();
    await expect(page.getByTestId("remove-worktree-dialog")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("remove-worktree-dialog")).toContainText(
      `Remove worktree ${body.path}`,
    );
    await expect(page.getByTestId("remove-worktree-keep")).toBeVisible();
    await expect(page.getByTestId("remove-worktree-remove")).toBeVisible();
    await page.getByTestId("remove-worktree-keep").click();
    await expect(page.getByTestId("remove-worktree-dialog")).toHaveCount(0);
  });
});
