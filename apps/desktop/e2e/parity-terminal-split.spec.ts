import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, createBoardCard, seedEnglishUi } from "./helpers";

let env: E2EEnv;
const desktopRoot = path.dirname(fileURLToPath(import.meta.url));
const projectDir = path.join(desktopRoot, ".data/sample-project");

function git(folder: string, args: string[]) {
  return execFileSync(
    "git",
    [
      "-c",
      "user.name=e2e",
      "-c",
      "user.email=e2e@code-studio.test",
      "-c",
      "commit.gpgsign=false",
      ...args,
    ],
    { cwd: folder, encoding: "utf8" },
  ).trim();
}

const PIX_ORIGINAL = `public final class PixRetryPolicy {
  public Duration backoff(int attempt) {
    if (attempt < 1) {
      return Duration.ZERO;
    }
    return Duration.ofMillis((long) Math.pow(2, attempt));
  }

  public int clamp(int attempt) {
    return Math.max(0, attempt);
  }

  public String label() {
    return "retry";
  }

  public boolean enabled() {
    return true;
  }

  public int maxAttempts() {
    return 5;
  }

  public Duration timeout() {
    return Duration.ofSeconds(2);
  }

  public String metric() {
    return "pix.retry";
  }
}
`;

const PIX_CHANGED = `public final class PixRetryPolicy {
  public Duration backoff(int attempt) {
    if (attempt < 0) {
      return Duration.ofMillis(1);
    }
    return Duration.ofMillis((long) Math.pow(2, attempt + 1));
  }

  public int clamp(int attempt) {
    return Math.max(1, attempt);
  }

  public String label() {
    return "pix-retry";
  }

  public boolean enabled() {
    return true;
  }

  public int maxAttempts() {
    return 8;
  }

  public Duration timeout() {
    return Duration.ofSeconds(3);
  }

  public String metric() {
    return "pix.retry.policy";
  }
}
`;

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("parity terminal split", () => {
  test.setTimeout(90_000);

  test("PTY, resize, split, move tab, and inline review reach the chat queue", async ({
    page,
    request,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    mkdirSync(path.join(projectDir, "src"), { recursive: true });
    writeFileSync(path.join(projectDir, "src/PixRetryPolicy.java"), PIX_ORIGINAL);
    git(projectDir, ["add", "src/PixRetryPolicy.java"]);
    try {
      git(projectDir, ["commit", "-m", "Add PixRetryPolicy"]);
    } catch {
      // The sample project already has this revision.
    }
    await page.goto("/board");
    const title = `E2E terminal split ${Date.now()}`;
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
    mkdirSync(path.join(folder, "src"), { recursive: true });
    writeFileSync(path.join(folder, "src/PixRetryPolicy.java"), PIX_CHANGED);

    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("chat-ide-mode-terminal").click();
    await expect(page.getByTestId("chat-ide-pty")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("chat-ide-pty")).toContainText(spec.path);
    await expect(page.getByTestId("chat-ide-pty")).toContainText(spec.branch);
    await expect(page.getByTestId("chat-ide-pty-screen")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("chat-ide-pty-screen").click();
    await page.keyboard.type("pwd");
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("chat-ide-pty")).toContainText(spec.path.split("/").at(-1) ?? "", {
      timeout: 15_000,
    });

    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(page.getByTestId("chat-ide-pty-footer")).toContainText("×");
    await page.getByTestId("ide-right-files").click();
    await expect(page.getByTestId("ide-file-tree")).toBeVisible();
    await expect(page.getByTestId("ide-file-tree").getByText("README.md")).toBeVisible({
      timeout: 10_000,
    });
    await page.getByTestId("chat-ide-mode-terminal").click();

    await expect(page.getByTestId("chat-ide-pty")).toBeVisible();
    await page.getByTestId("ide-split").click();
    await expect(page.getByTestId("ide-split-right")).toBeVisible();
    await page.getByTestId("ide-split-right").click();
    await expect(page.getByTestId("ide-editor-split")).toBeVisible();
    await expect(page.getByTestId("ide-editor-split-secondary")).toBeVisible();
    await expect(page.getByTestId("chat-ide-pty")).toBeVisible();
    await expect(page.getByTestId("card-git-single-file-header")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("card-git-single-file-header")).toContainText("PixRetryPolicy.java");
    await expect(page.getByTestId("card-git-pierre")).toHaveText("@pierre/diffs");
    await expect(page.getByTestId("card-git-diff")).not.toContainText("changed files");
    await expect(page.locator('[data-slot="dropdown-menu-content"]')).toHaveCount(0);

    await page.getByTestId("ide-split").click();
    await expect(page.getByTestId("ide-move-agent")).toBeVisible();
    await page.getByTestId("ide-move-agent").click();
    await expect(page.getByTestId("ide-editor-split-secondary").getByTestId("chat-ide")).toBeVisible({
      timeout: 10_000,
    });

    writeFileSync(path.join(folder, "retry.java"), "class Retry {\n  int n = 1;\n}\n");
    execFileSync("git", ["add", "retry.java"], { cwd: folder });
    await page.goto(`/git?card=${cardId}&file=retry.java`);
    await expect(page.getByTestId("card-git-review-note")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("card-git-review-input").fill("Add unit test for attempt = 0");
    await page.getByTestId("card-git-review-send").click();
    await expect
      .poll(async () => {
        const notes = await request.get(
          `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/review-notes`,
        );
        const rows = (await notes.json()) as { content: string }[];
        return rows.some((row) => row.content.includes("attempt = 0"));
      })
      .toBeTruthy();
    await expect
      .poll(async () => {
        const queue = await request.get(
          `${env.apiUrl}/api/projects/${env.projectId}/cards/${cardId}/follow-ups`,
        );
        const rows = (await queue.json()) as { content: string }[];
        return rows.some((row) => row.content.includes("attempt = 0"));
      })
      .toBeTruthy();
  });
});
