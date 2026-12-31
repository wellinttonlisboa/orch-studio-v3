import { mkdirSync } from "node:fs";
import path from "node:path";
import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;
const shotDir = path.join("/opt/cursor/artifacts", "phase-e");

test.beforeAll(async () => {
  env = loadE2EEnv();
  mkdirSync(shotDir, { recursive: true });
});

async function seedTheme(
  page: import("@playwright/test").Page,
  request: import("@playwright/test").APIRequestContext,
  projectId: string,
  theme: "light" | "dark",
) {
  await seedEnglishUi(page, projectId);
  const saved = await request.put(`${env.apiUrl}/api/settings`, {
    data: {
      theme,
      language: "en",
      developer_name: null,
      developer_email: null,
      developer_handle: null,
    },
  });
  expect(saved.ok()).toBeTruthy();
  await page.addInitScript((preference: "light" | "dark") => {
    const raw = window.localStorage.getItem("code-studio-ui");
    const prev = raw ? (JSON.parse(raw) as { state?: Record<string, unknown> }) : { state: {} };
    window.localStorage.setItem(
      "code-studio-ui",
      JSON.stringify({
        state: { ...prev.state, themePreference: preference, locale: "en" },
        version: 6,
      }),
    );
  }, theme);
}

async function waitForSidebar(page: import("@playwright/test").Page) {
  await expect(page.getByTestId("workspace-sidebar")).toBeVisible();
  await expect(page.locator("[data-testid^='workspace-card-']").first()).toBeVisible({
    timeout: 15_000,
  });
}

async function hideBottomPanel(page: import("@playwright/test").Page) {
  const panel = page.getByTestId("bottom-panel");
  if (await panel.isVisible().catch(() => false)) {
    await panel.getByRole("button", { name: "Hide" }).click();
    await expect(panel).toBeHidden({ timeout: 5_000 });
  }
}

async function captureKeyScreens(
  page: import("@playwright/test").Page,
  request: import("@playwright/test").APIRequestContext,
  theme: "light" | "dark",
) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await activateSampleProjectFromHub(page);
  await waitForSidebar(page);
  await hideBottomPanel(page);
  if (theme === "dark") {
    await expect(page.locator("html")).toHaveClass(/dark/);
    const canvas = await page.evaluate(() =>
      getComputedStyle(document.documentElement).getPropertyValue("--surface-canvas").trim(),
    );
    expect(canvas.toLowerCase()).toBe("#151515");
  } else {
    await expect(page.locator("html")).not.toHaveClass(/dark/);
  }

  await page.goto("/board");
  await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await expect(page.getByTestId("kanban-card").first()).toBeVisible({ timeout: 15_000 });
  await page.screenshot({ path: path.join(shotDir, `board-${theme}.png`), fullPage: true });

  await page.goto("/mission-control");
  await expect(page.getByTestId("mission-control")).toBeVisible();
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await page.screenshot({
    path: path.join(shotDir, `mission-control-${theme}.png`),
    fullPage: true,
  });

  await page.goto("/git");
  await expect(page.getByTestId("card-git-workspace")).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId("card-git-panel")).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId("card-git-empty")).toBeVisible({ timeout: 15_000 });
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await page.screenshot({ path: path.join(shotDir, `git-${theme}.png`), fullPage: true });

  await page.goto("/needs-you");
  await expect(
    page.getByTestId("needs-you-page").or(page.getByTestId("needs-you-empty")),
  ).toBeVisible({ timeout: 15_000 });
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await page.screenshot({ path: path.join(shotDir, `needs-you-${theme}.png`), fullPage: true });

  const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
  const body = (await board.json()) as { cards: { id: string }[] };
  const cardId = body.cards[0]?.id;
  expect(cardId).toBeTruthy();
  await page.goto(`/board/${cardId}?view=chat`);
  await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText("STAGE PIPELINE").or(page.getByText("Stage pipeline"))).toBeVisible({
    timeout: 15_000,
  });
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await page.screenshot({ path: path.join(shotDir, `chat-ide-${theme}.png`), fullPage: true });
  await expect(page.getByTestId("chat-ide-empty")).toBeVisible();
  await waitForSidebar(page);
  await page.screenshot({ path: path.join(shotDir, `empty-chat-${theme}.png`), fullPage: true });

  await page.getByTestId("chat-ide-mode-terminal").click();
  await expect(page.getByTestId("chat-ide-pty")).toBeVisible({ timeout: 15_000 });
  await waitForSidebar(page);
  await page.screenshot({ path: path.join(shotDir, `terminal-${theme}.png`), fullPage: true });

  await page.goto("/initiatives");
  await expect(
    page.getByTestId("initiatives-page").or(page.getByTestId("initiatives-empty")),
  ).toBeVisible({ timeout: 15_000 });
  await waitForSidebar(page);
  await hideBottomPanel(page);
  await page.screenshot({
    path: path.join(shotDir, `empty-initiatives-${theme}.png`),
    fullPage: true,
  });
}

test.describe("IDE light and dark theme", () => {
  test("key screens render in the dark palette", async ({ page, request }) => {
    await seedTheme(page, request, env.projectId, "dark");
    await captureKeyScreens(page, request, "dark");
  });

  test("key screens render in the light palette", async ({ page, request }) => {
    await seedTheme(page, request, env.projectId, "light");
    await captureKeyScreens(page, request, "light");
    await request.put(`${env.apiUrl}/api/settings`, {
      data: {
        theme: "system",
        language: "en",
        developer_name: null,
        developer_email: null,
        developer_handle: null,
      },
    });
  });
});
