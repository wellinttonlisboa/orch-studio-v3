import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";

let env: E2EEnv;
let savedProjects: { id: string; path: string; display_name: string }[] = [];

async function listProjects(request: import("@playwright/test").APIRequestContext) {
  const response = await request.get(`${env.apiUrl}/api/projects`);
  expect(response.ok()).toBeTruthy();
  return (await response.json()) as { id: string; path: string; display_name: string }[];
}

test.beforeAll(async ({ request }) => {
  test.setTimeout(180_000);
  env = loadE2EEnv();
  for (let attempt = 0; attempt < 240; attempt += 1) {
    const health = await request.get(`${env.apiUrl}/api/health`);
    const projects = await request.get(`${env.apiUrl}/api/projects`);
    if (health.ok() && projects.ok()) {
      savedProjects = (await projects.json()) as {
        id: string;
        path: string;
        display_name: string;
      }[];
      for (const project of savedProjects) {
        await request.delete(`${env.apiUrl}/api/projects/${project.id}`);
      }
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("code-server E2E seed did not become ready in time");
});

test.afterAll(async ({ request }) => {
  const current = await listProjects(request);
  for (const project of current) {
    await request.delete(`${env.apiUrl}/api/projects/${project.id}`);
  }
  for (const project of savedProjects) {
    await request.post(`${env.apiUrl}/api/projects`, {
      data: { id: project.id, path: project.path, display_name: project.display_name },
    });
  }
});

async function expectEqualWidthCardRow(
  page: import("@playwright/test").Page,
  containerTestId: string,
  cardTestIds: string[],
  options?: { spanContainer?: boolean },
) {
  const spanContainer = options?.spanContainer ?? true;
  const container = page.getByTestId(containerTestId);
  const row = page.getByTestId("project-start-action-cards");
  const [containerBox, rowBox] = await Promise.all([container.boundingBox(), row.boundingBox()]);
  expect(containerBox).not.toBeNull();
  expect(rowBox).not.toBeNull();
  if (!containerBox || !rowBox) {
    return;
  }
  if (spanContainer) {
    expect(Math.abs(rowBox.width - containerBox.width)).toBeLessThan(12);
  }
  const cardBoxes = await Promise.all(
    cardTestIds.map((id) => page.getByTestId(id).boundingBox()),
  );
  const widths = cardBoxes.map((box) => box?.width ?? 0);
  expect(Math.max(...widths) - Math.min(...widths)).toBeLessThan(4);
}

async function computedBackground(page: import("@playwright/test").Page, testId: string) {
  return page.getByTestId(testId).evaluate((el) => getComputedStyle(el).backgroundColor);
}

async function expectSameRowY(page: import("@playwright/test").Page, testIds: string[]) {
  const boxes = await Promise.all(testIds.map((id) => page.getByTestId(id).boundingBox()));
  const tops = boxes.map((box) => box?.y ?? 0);
  expect(Math.max(...tops) - Math.min(...tops)).toBeLessThan(4);
}

async function waitForDialogSettled(
  page: import("@playwright/test").Page,
  dialogTitle: string,
) {
  const dialog = page.getByRole("dialog", { name: dialogTitle });
  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAttribute("data-state", "open");
  await expect(dialog).toHaveCSS("opacity", "1", { timeout: 5_000 });
  await dialog.evaluate((el) => {
    const animations = el.getAnimations();
    return Promise.all(animations.map((a) => a.finished)).catch(() => undefined);
  });
}

async function expectDialogObscuresBackground(
  page: import("@playwright/test").Page,
  dialogTitle: string,
) {
  const dialog = page.getByRole("dialog", { name: dialogTitle });
  const hitsDialog = await dialog.evaluate((node) => {
    const rect = node.getBoundingClientRect();
    const x = rect.left + rect.width / 2;
    const y = rect.top + rect.height / 2;
    const top = document.elementFromPoint(x, y);
    return top !== null && node.contains(top);
  });
  expect(hitsDialog).toBe(true);
}

async function expectCentered(testId: string, page: import("@playwright/test").Page) {
  const box = await page.getByTestId(testId).boundingBox();
  const viewport = page.viewportSize();
  expect(box).not.toBeNull();
  expect(viewport).not.toBeNull();
  if (!box || !viewport) {
    return;
  }
  const centerX = box.x + box.width / 2;
  const viewportCenterX = viewport.width / 2;
  expect(Math.abs(centerX - viewportCenterX)).toBeLessThan(viewport.width * 0.12);
}

test.describe("Empty project states", () => {
  test.describe.configure({ timeout: 60_000 });

  test.beforeEach(async ({ page }) => {
    await page.setViewportSize({ width: 1024, height: 768 });
    await page.addInitScript(() => {
      window.localStorage.setItem(
        "code-studio-ui",
        JSON.stringify({
          state: {
            themePreference: "light",
            locale: "en",
            navCollapsed: true,
            sidebarMode: "rail",
            sidebarGroupsCollapsed: { delivery: false, engineering: false, workspace: false },
            hiddenSidebarNavItemIds: [],
            activeProjectId: null,
            projectsViewMode: "cards",
            projectsPageSize: 60,
          },
          version: 6,
        }),
      );
      document.documentElement.classList.remove("dark");
      document.documentElement.lang = "en";
    });
  });

  test("overview and projects hubs show centered empty states", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByTestId("home-first-project")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("project-start-action-cards")).toBeVisible();
    await expect(page.getByTestId("project-start-action-cards")).toHaveAttribute(
      "data-layout",
      "row",
    );
    await expectEqualWidthCardRow(page, "home-first-project", [
      "home-first-open",
      "home-first-clone",
      "home-first-new",
    ]);
    const rowCard = await page.getByTestId("home-first-open").boundingBox();
    expect(rowCard?.height).toBeGreaterThan(112);
    expect(rowCard?.height).toBeLessThan(220);
    const cardBg = await computedBackground(page, "home-first-open");
    const agentsBg = await computedBackground(page, "agents-home-frame");
    expect(cardBg).toBe(agentsBg);
    const descriptionHeight = await page.getByTestId("home-first-open").evaluate((card) => {
      const desc = card.querySelector("span.text-muted-foreground") as HTMLElement | null;
      if (!desc) {
        return 0;
      }
      const style = getComputedStyle(desc);
      const lineHeight = Number.parseFloat(style.lineHeight);
      return { height: desc.getBoundingClientRect().height, lineHeight };
    });
    expect(descriptionHeight.height).toBeLessThanOrEqual(descriptionHeight.lineHeight * 2 + 2);
    await expectCentered("home-first-project", page);
    await page.screenshot({ path: "/opt/cursor/artifacts/overview-empty-light.png", fullPage: true });
    await page.getByTestId("home-first-open").hover();
    await page.screenshot({
      path: "/opt/cursor/artifacts/overview-card-hover-light.png",
      fullPage: true,
    });

    await page.goto("/projects");
    await expect(page.getByTestId("projects-empty-state")).toBeVisible({ timeout: 20_000 });
    const rings = await page.getByTestId("projects-empty-hero-rings").boundingBox();
    const heroIcon = await page.getByTestId("projects-empty-hero-icon").boundingBox();
    expect(rings?.width).toBeGreaterThan(218);
    expect(rings?.width).toBeLessThan(232);
    expect(heroIcon?.width).toBeGreaterThan(106);
    expect(heroIcon?.width).toBeLessThan(118);
    await expect(page.getByTestId("project-start-action-cards")).toBeVisible();
    await expect(page.getByTestId("project-start-action-cards")).toHaveAttribute(
      "data-layout",
      "tile",
    );
    await expectSameRowY(page, [
      "projects-empty-open",
      "projects-empty-clone",
      "projects-empty-new",
    ]);
    const tileIds = ["projects-empty-open", "projects-empty-clone", "projects-empty-new"];
    const tileBoxes = await Promise.all(tileIds.map((id) => page.getByTestId(id).boundingBox()));
    const tileWidths = tileBoxes.map((box) => box?.width ?? 0);
    const tileHeights = tileBoxes.map((box) => box?.height ?? 0);
    expect(Math.max(...tileWidths) - Math.min(...tileWidths)).toBeLessThan(2);
    expect(Math.max(...tileHeights) - Math.min(...tileHeights)).toBeLessThan(2);
    const borderStyle = await page.getByTestId("projects-empty-open").evaluate((btn) => {
      return getComputedStyle(btn).borderTopStyle;
    });
    expect(borderStyle).toBe("solid");
    for (const id of tileIds) {
      const box = await page.getByTestId(id).boundingBox();
      expect(box).not.toBeNull();
      if (box) {
        expect(box.height).toBeGreaterThan(65);
        expect(box.height).toBeLessThan(80);
        expect(box.y).toBeLessThan(700);
      }
      const singleLineLabel = await page.getByTestId(id).evaluate((btn) => {
        const label = btn.querySelectorAll(":scope > span")[1] as HTMLElement | undefined;
        if (!label) {
          return false;
        }
        const lineHeight = Number.parseFloat(getComputedStyle(label).lineHeight);
        return label.getBoundingClientRect().height <= lineHeight + 2;
      });
      expect(singleLineLabel).toBe(true);
    }
    await expect(page.getByTestId("projects-add")).toHaveCount(0);
    await expectCentered("projects-empty-state", page);
    await page.screenshot({ path: "/opt/cursor/artifacts/projects-empty-light.png", fullPage: true });
    for (const [tileId, dialogTitle, shot] of [
      ["projects-empty-open", "Open folder", "projects-dialog-open-light.png"],
      ["projects-empty-clone", "Clone repository", "projects-dialog-clone-light.png"],
      ["projects-empty-new", "New project", "projects-dialog-new-light.png"],
    ] as const) {
      await page.getByTestId(tileId).click();
      await waitForDialogSettled(page, dialogTitle);
      await expectDialogObscuresBackground(page, dialogTitle);
      await page.screenshot({ path: `/opt/cursor/artifacts/${shot}` });
      await page.getByTestId("add-project-cancel").click();
      await expect(page.getByRole("dialog", { name: dialogTitle })).toHaveCount(0);
    }
  });

  test("empty states in dark theme", async ({ page }) => {
    await page.addInitScript(() => {
      const raw = window.localStorage.getItem("code-studio-ui");
      const prev = raw ? (JSON.parse(raw) as { state?: Record<string, unknown> }) : { state: {} };
      window.localStorage.setItem(
        "code-studio-ui",
        JSON.stringify({ state: { ...prev.state, themePreference: "dark" }, version: 6 }),
      );
      document.documentElement.classList.add("dark");
    });
    await page.goto("/projects");
    await expect(page.getByTestId("projects-empty-state")).toBeVisible({ timeout: 20_000 });
    await page.screenshot({ path: "/opt/cursor/artifacts/projects-empty-dark.png", fullPage: true });
    await page.goto("/");
    await expect(page.getByTestId("home-first-project")).toBeVisible({ timeout: 20_000 });
    await page.screenshot({ path: "/opt/cursor/artifacts/overview-empty-dark.png", fullPage: true });
  });
});