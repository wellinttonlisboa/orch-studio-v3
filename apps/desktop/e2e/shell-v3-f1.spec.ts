import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;
const shotDir = path.join("/opt/cursor/artifacts", "shell-v3-f1");

test.beforeAll(async () => {
  env = loadE2EEnv();
  mkdirSync(shotDir, { recursive: true });
});

async function firstCardId(request: import("@playwright/test").APIRequestContext) {
  const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
  const body = (await board.json()) as { cards: { id: string; title: string }[] };
  const quoted = body.cards.find((card) => card.title.includes("Quoted"));
  const cardId = quoted?.id ?? body.cards[0]?.id;
  expect(cardId).toBeTruthy();
  return cardId as string;
}

async function seedTheme(
  page: import("@playwright/test").Page,
  request: import("@playwright/test").APIRequestContext,
  theme: "light" | "dark",
) {
  await seedEnglishUi(page, env.projectId);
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

function restoreSampleRemote() {
  const projectDir = path.join(path.dirname(new URL(import.meta.url).pathname), ".data", "sample-project");
  try {
    execFileSync("git", ["-C", projectDir, "remote", "set-url", "origin", "https://gitlab.com/e2e/sample.git"]);
  } catch {
    execFileSync("git", ["-C", projectDir, "remote", "add", "origin", "https://gitlab.com/e2e/sample.git"]);
  }
}

async function ensureWorkingCards(request: import("@playwright/test").APIRequestContext) {
  const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board/projection`);
  const body = (await board.json()) as {
    cards: { id: string; title: string; board_column: string | null }[];
  };
  if (body.cards.some((card) => card.board_column === "working")) {
    return;
  }
  const hold = path.join(path.dirname(new URL(import.meta.url).pathname), ".data", "hold-runs");
  mkdirSync(path.dirname(hold), { recursive: true });
  writeFileSync(hold, "e2e-hold");
  for (const card of body.cards.filter(
    (own) => own.title.includes("Pix Automatico") || own.title.includes("Outbox dispatcher"),
  )) {
    const started = await request.post(
      `${env.apiUrl}/api/projects/${env.projectId}/cards/${card.id}/runs`,
      {
        data: {
          prompt: card.title,
          provider_slug: "claude_code",
          permission_ceiling: "approval_required",
        },
      },
    );
    expect(started.ok(), await started.text()).toBeTruthy();
  }
}

async function expectAtMostOneRailActive(page: import("@playwright/test").Page) {
  const rail = page.getByTestId("app-sidebar");
  await expect(rail).toBeVisible();
  const active = rail.locator(
    "a[aria-current='page'], button[aria-current='page'], a.bg-frame-active, button.bg-frame-active",
  );
  const ids = await active.evaluateAll((nodes) =>
    nodes.map((node) => node.getAttribute("data-testid") ?? node.getAttribute("aria-label")),
  );
  expect(ids.length, `active rail items: ${ids.join(", ")}`).toBeLessThanOrEqual(1);
}

async function hideBottomPanel(page: import("@playwright/test").Page) {
  const panel = page.getByTestId("bottom-panel");
  if (await panel.isVisible().catch(() => false)) {
    await panel.getByRole("button", { name: "Hide" }).click();
    await expect(panel).toBeHidden({ timeout: 5_000 });
  }
}

test.describe("Shell v3 F1 chrome and stacked navigation", () => {
  test("rail order, wordmark, and no active bar", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("brand-wordmark")).toBeVisible();
    const rail = page.getByTestId("app-sidebar");
    const ids = await rail
      .locator(
        "[data-testid^='sidebar-nav-']:not([data-testid='sidebar-nav-scroll']):not([data-testid='sidebar-nav-settings']), [data-testid='needs-you-rail'], [data-testid='sidebar-more-trigger']",
      )
      .evaluateAll((nodes) => nodes.map((node) => node.getAttribute("data-testid")));
    expect(ids.slice(0, 7)).toEqual([
      "needs-you-rail",
      "sidebar-nav-overview",
      "sidebar-nav-workspaces",
      "sidebar-nav-missionControl",
      "sidebar-nav-board",
      "sidebar-nav-knowledge",
      "sidebar-more-trigger",
    ]);
    const activeBar = await page
      .locator(
        "[data-testid='app-sidebar'] .bg-accent-brand.w-0\\.5, [data-testid='app-sidebar'] [data-active-bar]",
      )
      .count();
    expect(activeBar).toBe(0);
    await expect(page.getByTestId("workspace-sidebar")).toBeVisible();
    await expect(page.locator("[data-testid^='workspace-card-']").first()).toBeVisible({
      timeout: 15_000,
    });
    await expectAtMostOneRailActive(page);
  });

  test("at most one rail item is active on every main route and with a card open", async ({
    page,
    request,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    const cardId = await firstCardId(request);
    for (const route of [
      "/",
      "/workspaces",
      "/mission-control",
      "/needs-you",
      "/board",
      "/knowledge",
      "/settings",
    ]) {
      await page.goto(route);
      await expect(page.getByTestId("app-sidebar")).toBeVisible({ timeout: 15_000 });
      await expectAtMostOneRailActive(page);
      const current = page.getByTestId("app-sidebar").locator("[aria-current='page']");
      expect(await current.count()).toBe(1);
    }

    await page.goto("/board");
    await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("kanban-card").first().click();
    await expect(page.getByTestId("shell-slide-over")).toBeVisible({ timeout: 15_000 });
    await expectAtMostOneRailActive(page);
    await expect(page.getByTestId("sidebar-nav-board")).toHaveAttribute("aria-current", "page");
    await expect(page.getByTestId("sidebar-nav-workspaces")).not.toHaveAttribute(
      "aria-current",
      "page",
    );

    await page.goto("/board");
    const treeCard = page.getByTestId(`workspace-card-${cardId}`);
    await expect(treeCard).toBeVisible({ timeout: 15_000 });
    await treeCard.scrollIntoViewIfNeeded();
    await treeCard.click();
    await expect(page.getByTestId("shell-slide-over")).toBeVisible({ timeout: 15_000 });
    await expectAtMostOneRailActive(page);
    await expect(page.getByTestId("sidebar-nav-workspaces")).toHaveAttribute("aria-current", "page");
    await expect(page.getByTestId("sidebar-nav-board")).not.toHaveAttribute("aria-current", "page");
  });

  test("opening a card stacks a slide-over, Esc closes it, and history walks back", async ({
    page,
    request,
  }) => {
    await seedTheme(page, request, "light");
    await activateSampleProjectFromHub(page);
    const cardId = await firstCardId(request);
    await page.goto("/board");
    await expect(page.getByTestId(`workspace-card-${cardId}`)).toBeVisible({ timeout: 15_000 });
    await page.getByTestId(`workspace-card-${cardId}`).click();
    await expect(page.getByTestId("shell-stacked-workbench")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("shell-card-list")).toBeVisible();
    await expect(page.getByTestId("shell-slide-over")).toBeVisible();
    await expect(page.getByTestId("chat-ide")).toBeVisible();
    await expectAtMostOneRailActive(page);
    await page.screenshot({ path: path.join(shotDir, "card-open-light.png"), fullPage: true });

    await page.goto(`/file?card=${cardId}&path=README.md`);
    await expect(page.getByTestId("shell-slide-over")).toBeVisible({ timeout: 15_000 });
    await page.screenshot({ path: path.join(shotDir, "second-panel-light.png"), fullPage: true });

    await page.keyboard.press("Escape");
    await expect(page).toHaveURL(new RegExp(`/board/${cardId}`));
    await page.getByTestId("shell-nav-back").click();
    await expect(page).toHaveURL(/\/file/);
    await page.getByTestId("shell-nav-forward").click();
    await expect(page).toHaveURL(new RegExp(`/board/${cardId}`));
  });

  test("open panel restores after relaunch", async ({ page, request }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    const cardId = await firstCardId(request);
    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
    await page.evaluate(() => {
      window.sessionStorage.removeItem("code-studio-shell-boot");
    });
    await page.goto("/");
    await expect(page).toHaveURL(new RegExp(`/board/${cardId}`));
    await expect(page.getByTestId("shell-slide-over")).toBeVisible({ timeout: 15_000 });
  });

  test("light and dark screenshots of the F1 surfaces", async ({ page, request }) => {
    test.setTimeout(90_000);
    restoreSampleRemote();
    await ensureWorkingCards(request);
    const cardId = await firstCardId(request);
    await page.setViewportSize({ width: 1440, height: 900 });
    for (const theme of ["light", "dark"] as const) {
      await seedTheme(page, request, theme);
      await activateSampleProjectFromHub(page);

      await page.goto("/");
      await expect(page.getByTestId("ide-right-empty")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("workspace-sidebar")).not.toContainText("Loading…", {
        timeout: 15_000,
      });
      await hideBottomPanel(page);
      await page.screenshot({
        path: path.join(shotDir, `empty-right-${theme}.png`),
        fullPage: true,
      });

      await page.goto("/board");
      await expect(page.getByTestId(`workspace-card-${cardId}`)).toBeVisible({ timeout: 15_000 });
      await page.getByTestId(`workspace-card-${cardId}`).click();
      await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("workspace-sidebar")).not.toContainText("Loading…", {
        timeout: 15_000,
      });
      await expectAtMostOneRailActive(page);
      await expect(page.getByTestId("sidebar-nav-workspaces")).toHaveAttribute(
        "aria-current",
        "page",
      );
      await hideBottomPanel(page);
      await page.screenshot({
        path: path.join(shotDir, `card-open-${theme}.png`),
        fullPage: true,
      });

      await page.goto(`/file?card=${cardId}&path=README.md`);
      await expect(page.getByTestId("shell-slide-over")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("workspace-sidebar")).not.toContainText("Loading…", {
        timeout: 15_000,
      });
      await hideBottomPanel(page);
      await page.screenshot({
        path: path.join(shotDir, `second-panel-${theme}.png`),
        fullPage: true,
      });

      await page.goto("/board");
      await expect(page.getByTestId("board-kanban")).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("board-kanban")).not.toContainText("Loading…", {
        timeout: 15_000,
      });
      await expect(page.getByTestId("kanban-card").first()).toBeVisible({ timeout: 15_000 });
      await expect(page.getByTestId("board-column-needs_you")).toContainText("Webhook");
      await expect(page.getByTestId("board-column-working")).toContainText("Pix Automatico");
      await expect(page.getByTestId("board-column-waiting")).toContainText("Pix QR");
      await expect(page.getByTestId("board-column-in_review")).toContainText("Bankslip");
      await expect(page.getByTestId("board-column-done")).toContainText("Keycloak");
      await hideBottomPanel(page);
      await page.screenshot({ path: path.join(shotDir, `board-${theme}.png`), fullPage: true });

      await page.goto("/needs-you");
      await expect(
        page.getByTestId("needs-you-page").or(page.getByTestId("needs-you-empty")),
      ).toBeVisible({ timeout: 15_000 });
      await hideBottomPanel(page);
      await page.screenshot({ path: path.join(shotDir, `needs-you-${theme}.png`), fullPage: true });
    }
  });
});
