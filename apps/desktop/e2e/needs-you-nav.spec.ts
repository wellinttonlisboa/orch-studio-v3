import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";

let env: E2EEnv;
const roots: string[] = [];

async function waitForServer(request: import("@playwright/test").APIRequestContext) {
  for (let attempt = 0; attempt < 160; attempt += 1) {
    const health = await request.get(`${env.apiUrl}/api/health`);
    if (health.ok()) {
      return;
    }
    await new Promise((resolve) => {
      setTimeout(resolve, 250);
    });
  }
  throw new Error("code-server E2E seed did not become ready in time");
}

async function seedUi(
  page: import("@playwright/test").Page,
  activeProjectId: string,
  sidebarMode: "rail" | "expanded",
) {
  await page.addInitScript(
    ({ activeId, mode }: { activeId: string; mode: "rail" | "expanded" }) => {
      window.localStorage.setItem(
        "code-studio-ui",
        JSON.stringify({
          state: {
            themePreference: "light",
            locale: "en",
            navCollapsed: mode === "rail",
            sidebarMode: mode,
            sidebarGroupsCollapsed: { delivery: false, engineering: false, workspace: false },
            hiddenSidebarNavItemIds: [],
            activeProjectId: activeId,
            projectsViewMode: "cards",
            projectsPageSize: 60,
          },
          version: 6,
        }),
      );
      document.documentElement.lang = "en";
    },
    { activeId: activeProjectId, mode: sidebarMode },
  );
}

async function registerProject(
  request: import("@playwright/test").APIRequestContext,
  folder: string,
  displayName: string,
) {
  const response = await request.post(`${env.apiUrl}/api/projects`, {
    data: { path: folder, display_name: displayName },
  });
  expect(response.ok()).toBeTruthy();
  return (await response.json()) as { id: string };
}

function freshFolder(name: string) {
  const folder = path.join(tmpdir(), `needs-you-${name}-${Date.now()}`);
  mkdirSync(folder, { recursive: true });
  roots.push(folder);
  return folder;
}

type DoctorCheckDto = {
  id: string;
  category: string;
  severity: string;
  detail?: string | null;
  subtitle?: string | null;
  remedy?: string | null;
};

type DoctorReportDto = {
  project_id?: string | null;
  overall_status: string;
  pass_count: number;
  warn_count: number;
  fail_count: number;
  checks: DoctorCheckDto[];
  checked_at_epoch_ms: number | null;
};

/** A report with every finding passed, including an agent on this computer. */
async function healthyDoctorReport(
  request: import("@playwright/test").APIRequestContext,
  projectId: string,
) {
  const response = await request.get(`${env.apiUrl}/api/projects/${projectId}/doctor`);
  expect(response.ok()).toBeTruthy();
  const body = (await response.json()) as DoctorReportDto;
  const checks = body.checks
    .filter((check) => check.id !== "no_agent")
    .map((check) => ({ ...check, severity: "pass", remedy: null }));
  if (!checks.some((check) => check.category === "agents" && check.severity === "pass")) {
    checks.push({
      id: "agent_claude",
      category: "agents",
      severity: "pass",
      detail: "Claude Code",
      subtitle: null,
      remedy: null,
    });
  }
  return {
    ...body,
    checks,
    fail_count: 0,
    warn_count: 0,
    pass_count: checks.length,
    overall_status: "healthy",
  };
}

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  await waitForServer(request);
});

test.afterAll(async ({ request }) => {
  const projects = (await (await request.get(`${env.apiUrl}/api/projects`)).json()) as {
    id: string;
    display_name: string;
  }[];
  for (const project of projects) {
    if (project.display_name.startsWith("Needs you ")) {
      await request.delete(`${env.apiUrl}/api/projects/${project.id}`);
    }
  }
  for (const folder of roots) {
    rmSync(folder, { recursive: true, force: true });
  }
});

test.describe("Needs you navigation", () => {
  test.use({ viewport: { width: 1280, height: 800 } });

  test("doctor-only click lands on health with highlighted problem rows", async ({
    page,
    request,
  }) => {
    const folder = freshFolder("doctor");
    const project = await registerProject(request, folder, "Needs you doctor");
    await seedUi(page, project.id, "rail");
    await page.goto("/board");
    const rail = page.getByTestId("needs-you-rail");
    await expect(rail).toBeVisible({ timeout: 20_000 });
    await expect(rail).not.toHaveAttribute("aria-label", "You're all caught up");
    await rail.click();
    await expect(page).toHaveURL(/\/doctor\?highlight=problems/);
    const highlighted = page.locator("[data-health-problem][data-highlighted='true']");
    await expect(highlighted.first()).toBeVisible({ timeout: 15_000 });
    expect(await highlighted.count()).toBeGreaterThan(0);
  });

  test("mixed sources open the chooser popover", async ({ page, request }) => {
    const folder = freshFolder("mixed");
    writeFileSync(path.join(folder, "AGENTS.md"), "# rules\n");
    const project = await registerProject(request, folder, "Needs you mixed");
    await request.post(`${env.apiUrl}/api/projects/${project.id}/doctor/repairs`, {
      data: { remedy: "prepare_project" },
    });
    // An installed agent can leave Health clean after a repository is made. Keep Git missing
    // so Health still waits beside the board, and Needs you opens the chooser.
    const card = await request.post(`${env.apiUrl}/api/projects/${project.id}/cards`, {
      data: { title: "Add login page" },
    });
    expect(card.ok()).toBeTruthy();
    const created = (await card.json()) as { id: string };
    const approval = await request.post(`${env.apiUrl}/api/projects/${project.id}/approvals`, {
      data: {
        card_id: created.id,
        scope_token: "refine",
        scope_label: "Refine",
        required: true,
        requested_by: "e2e",
      },
    });
    expect(approval.ok()).toBeTruthy();
    const questionCard = await request.post(`${env.apiUrl}/api/projects/${project.id}/cards`, {
      data: { title: "Set up project layout" },
    });
    const asked = (await questionCard.json()) as { id: string };
    const question = await request.post(`${env.apiUrl}/api/projects/${project.id}/questions`, {
      data: {
        card_id: asked.id,
        prompt: "Set up project layout",
        choices: [],
        blocking: true,
      },
    });
    expect(question.ok()).toBeTruthy();
    await seedUi(page, project.id, "rail");
    await page.goto("/board");
    const rail = page.getByTestId("needs-you-rail");
    await expect(rail).toBeVisible({ timeout: 20_000 });
    await rail.click();
    await expect(page.getByTestId("needs-you-popover")).toBeVisible();
    await expect(page.getByText("Choose what to resolve")).toBeVisible();
    await expect(page.getByTestId("needs-you-open-health")).toBeVisible();
  });

  test("zero state keeps the Inbox muted and does not route", async ({ page, request }) => {
    const folder = freshFolder("zero");
    writeFileSync(path.join(folder, "AGENTS.md"), "# rules\n");
    const project = await registerProject(request, folder, "Needs you zero");
    for (const remedy of [
      "prepare_project",
      "create_repository",
      "create_constitution",
      "create_agent_rules",
    ]) {
      await request.post(`${env.apiUrl}/api/projects/${project.id}/doctor/repairs`, {
        data: { remedy },
      });
    }
    const healthy = await healthyDoctorReport(request, project.id);
    await page.route(
      (url) => url.pathname === `/api/projects/${project.id}/doctor`,
      async (route) => {
        await route.fulfill({ json: healthy });
      },
    );
    await seedUi(page, project.id, "rail");
    await page.goto("/doctor");
    await expect(page.getByText("All good")).toBeVisible({ timeout: 20_000 });
    const rail = page.getByTestId("needs-you-rail");
    await expect(rail).toBeVisible({ timeout: 20_000 });
    await expect(rail).toHaveAttribute("aria-label", "You're all caught up", { timeout: 20_000 });
    await rail.hover();
    await expect(page.getByRole("tooltip")).toHaveText("You're all caught up");
    const before = page.url();
    await rail.click();
    expect(page.url()).toBe(before);
    await expect(page.locator("[data-testid='needs-you-rail'] span")).toHaveCount(0);
  });
});
