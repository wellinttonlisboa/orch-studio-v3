import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi, createBoardCard } from "./helpers";

let env: E2EEnv;
const desktopRoot = path.dirname(fileURLToPath(import.meta.url));
const projectDir = path.join(desktopRoot, ".data/sample-project");
const remoteDir = path.join(desktopRoot, ".data/sample-remote.git");

function git(folder: string, args: string[]) {
  return execFileSync(
    "git",
    ["-c", "user.name=e2e", "-c", "user.email=e2e@code-studio.test", "-c", "commit.gpgsign=false", ...args],
    { cwd: folder, encoding: "utf8" },
  ).trim();
}

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("parity git panel", () => {
  test("legacy /git opens the card Git panel and keeps the selected file", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/git");
    await expect(page).toHaveURL(/\/git/);
    await expect(page.getByTestId("card-git-workspace")).toBeVisible({ timeout: 15_000 });
  });

  test("stages, commits, and pushes a card worktree to a local bare remote", async ({
    page,
    request,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);

    mkdirSync(remoteDir, { recursive: true });
    if (!existsSync(path.join(remoteDir, "HEAD"))) {
      git(remoteDir, ["init", "--bare"]);
    }
    try {
      git(projectDir, ["remote", "add", "origin", remoteDir]);
    } catch {
      git(projectDir, ["remote", "set-url", "origin", remoteDir]);
    }
    git(projectDir, ["push", "-u", "origin", "main"]);

    const title = `E2E Git panel ${Date.now()}`;
    await page.goto("/board");
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    const card = page.getByTestId("kanban-card").filter({ hasText: title }).first();
    await expect(card).toBeVisible({ timeout: 10_000 });
    const cardId = await card.getAttribute("data-card-id");
    expect(cardId).toBeTruthy();

    const worktree = await request.get(
      `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/worktree`,
    );
    const spec = (await worktree.json()) as { path: string; branch: string };
    const folder = path.join(projectDir, spec.path);
    writeFileSync(path.join(folder, "retry.java"), "class Retry {}\n");
    git(folder, ["config", "user.name", "e2e"]);
    git(folder, ["config", "user.email", "e2e@code-studio.test"]);

    await page.goto(`/git?card=${cardId}&file=retry.java`);
    await expect(page.getByTestId("card-git-panel")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("card-git-diff")).toBeVisible();
    await expect(page.locator("[data-pierre-diffs], diffs-container, [data-code]").first()).toBeVisible({
      timeout: 15_000,
    });
    await page.getByTestId("card-git-diff-style-split").click();
    await expect(page.getByTestId("card-git-diff").locator("[data-diff-style='split']")).toBeVisible();
    await page.getByTestId("card-git-diff-style-unified").click();

    await page.getByTestId("card-git-stage-all").click();
    await expect(page.getByTestId("card-git-unstage-all")).toBeEnabled({ timeout: 10_000 });
    await page.getByTestId("card-git-commit-message").fill("add retry");
    await page.getByTestId("card-git-commit").click();
    await expect(page.getByText("add retry")).toBeVisible({ timeout: 10_000 });

    const pushed = await request.post(
      `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/git/push`,
      { data: { force: false, confirm_force: false } },
    );
    expect(pushed.ok()).toBeTruthy();
    expect(git(remoteDir, ["rev-parse", spec.branch]).length).toBeGreaterThan(0);
    expect(git(projectDir, ["status", "--porcelain"]).includes("retry.java")).toBe(false);

    try {
      git(projectDir, ["remote", "set-url", "origin", "https://gitlab.com/e2e/sample.git"]);
    } catch {
      git(projectDir, ["remote", "add", "origin", "https://gitlab.com/e2e/sample.git"]);
    }
  });
});
