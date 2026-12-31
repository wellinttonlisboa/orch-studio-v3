import { mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { loadE2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

const shotDir = path.join("/opt/cursor/artifacts", "initiatives");

function git(cwd: string, args: string[]) {
  execFileSync("git", args, {
    cwd,
    env: {
      ...process.env,
      GIT_AUTHOR_NAME: "Initiative E2E",
      GIT_AUTHOR_EMAIL: "initiative@code-studio.test",
      GIT_COMMITTER_NAME: "Initiative E2E",
      GIT_COMMITTER_EMAIL: "initiative@code-studio.test",
    },
  });
}

async function seedRepo(id: string, name: string) {
  const dir = path.join(tmpdir(), `cs-init-${id}`);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(path.join(dir, ".code"), { recursive: true });
  writeFileSync(
    path.join(dir, ".code", "project.toml"),
    '[git]\ndefault_remote = "origin"\ndefault_base_branch = "main"\n',
  );
  writeFileSync(path.join(dir, ".code", "constitution.md"), "Amounts stay in cents.\n");
  writeFileSync(path.join(dir, "AGENTS.md"), `# ${name}\n`);
  git(dir, ["init", "-b", "main"]);
  writeFileSync(path.join(dir, "README.md"), `# ${name}\n`);
  git(dir, ["add", "."]);
  git(dir, ["commit", "-m", "init"]);
  return dir;
}

test.describe("Initiatives", () => {
  test.use({
    viewport: { width: 1280, height: 800 },
    deviceScaleFactor: 2,
  });

  test("five initiative screens", async ({ page, request }) => {
    test.setTimeout(180_000);
    mkdirSync(shotDir, { recursive: true });
    rmSync(path.join(path.dirname(new URL(import.meta.url).pathname), ".data", "hold-runs"), {
      force: true,
    });
    await page.setViewportSize({ width: 1280, height: 800 });
    const env = loadE2EEnv();
    const shared = await seedRepo("sansys-shared", "sansys-shared");
    const pay = await seedRepo("sansys-pay", "sansys-pay");
    const agency = await seedRepo("sansys-agency", "sansys-agency");
    for (const [id, dir, name] of [
      ["sansys-shared", shared, "sansys-shared"],
      ["sansys-pay", pay, "sansys-pay"],
      ["sansys-agency", agency, "sansys-agency"],
    ] as const) {
      const listed = await request.get(`${env.apiUrl}/api/projects`);
      const projects = (await listed.json()) as { id: string }[];
      if (!projects.some((own) => own.id === id)) {
        const added = await request.post(`${env.apiUrl}/api/projects`, {
          data: { path: dir, display_name: name, id },
        });
        expect(added.ok(), await added.text()).toBe(true);
      }
    }
    const icons = {
      "sansys-shared": { type: "initials", text: "SS", color: "green" },
      "sansys-pay": { type: "initials", text: "SP", color: "violet" },
      "sansys-agency": { type: "initials", text: "SA", color: "blue" },
    } as const;
    for (const [id, name] of [
      ["sansys-shared", "sansys-shared"],
      ["sansys-pay", "sansys-pay"],
      ["sansys-agency", "sansys-agency"],
    ] as const) {
      const painted = await request.put(`${env.apiUrl}/api/projects/${id}/identity`, {
        data: { display_name: name, icon: icons[id] },
      });
      expect(painted.ok(), await painted.text()).toBe(true);
    }
    const leftover = await request.get(`${env.apiUrl}/api/initiatives`);
    if (leftover.ok()) {
      const rows = (await leftover.json()) as { id: string; status: string }[];
      for (const row of rows) {
        if (row.status !== "canceled" && row.status !== "done") {
          await request.post(`${env.apiUrl}/api/initiatives/${row.id}/cancel`, {
            data: { confirmed: true },
          });
        }
      }
    }
    const workspaces = await request.get(`${env.apiUrl}/api/project-workspaces`);
    const existing = (await workspaces.json()) as { id: string }[];
    if (!existing.some((own) => own.id === "sansys")) {
      const created = await request.post(`${env.apiUrl}/api/project-workspaces`, {
        data: {
          name: "Sansys",
          id: "sansys",
          project_ids: ["sansys-shared", "sansys-pay", "sansys-agency"],
        },
      });
      expect(created.ok(), await created.text()).toBe(true);
    }

    await seedEnglishUi(page, "e2e_sample");
    await page.addInitScript(() => {
      const raw = window.localStorage.getItem("code-studio-ui");
      const prev = raw ? (JSON.parse(raw) as { state?: Record<string, unknown> }) : { state: {} };
      window.localStorage.setItem(
        "code-studio-ui",
        JSON.stringify({
          state: {
            ...prev.state,
            themePreference: "light",
            locale: "en",
            sidebarMode: "rail",
            navCollapsed: true,
          },
          version: 5,
        }),
      );
    });
    await page.goto("/mission-control");
    if (await page.getByRole("button", { name: "Show only the icons of the menu" }).count()) {
      await page.getByTestId("sidebar-mode-toggle").click();
    }
    await page.getByTestId("mission-control").getByRole("button", { name: /New request/ }).click();
    await expect(page.getByTestId("new-request")).toBeVisible();
    await page.getByRole("button", { name: "Work type" }).click();
    await page.getByRole("button", { name: /^Initiative/ }).click();
    await expect(page.locator('[data-slot="popover-content"]')).toHaveCount(0);
    await expect(page.getByText("What should these projects build together?")).toBeVisible();
    await expect(page.getByText("How an Initiative works")).toBeVisible();
    await page.screenshot({
      path: path.join(shotDir, "01-new-request-initiative.png"),
    });

    await page.getByTestId("initiative-project-chip").click();
    await expect(page.getByTestId("initiative-project-picker")).toBeVisible();
    await expect(page.getByRole("button", { name: "Done" })).toBeVisible();
    await expect(page.getByTestId("initiative-project-picker")).toHaveCSS("opacity", "1");
    await page.screenshot({
      path: path.join(shotDir, "02-new-request-initiative-projects.png"),
    });
    await page.getByRole("button", { name: "Done" }).click();

    await page.getByLabel("Describe the change across projects...").fill("Pix Automatico v2");
    await page.getByRole("button", { name: "Send" }).click();
    await expect(page.getByTestId("initiative-detail")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("initiative-status")).toHaveText("Awaiting contract approval");
    await page.screenshot({
      path: path.join(shotDir, "03-initiative-contract-approval.png"),
    });

    const hold = path.join(
      path.dirname(new URL(import.meta.url).pathname),
      ".data",
      "hold-runs",
    );
    mkdirSync(path.dirname(hold), { recursive: true });
    writeFileSync(hold, "sansys-shared");
    try {
      const approveResponse = page.waitForResponse(
        (response) =>
          response.url().includes("/approve-contract") && response.request().method() === "POST",
      );
      await page.getByRole("button", { name: "Approve contract" }).click();
      const approved = await approveResponse;
      expect(approved.ok(), await approved.text()).toBe(true);
      await expect(page.getByTestId("initiative-status")).toHaveText("Running", { timeout: 60_000 });
      await expect(page.getByText(/1\/3 repos done/)).toBeVisible({ timeout: 60_000 });
      await expect(page.getByText("Implementing", { exact: true })).toBeVisible();
      await page.screenshot({
        path: path.join(shotDir, "04-initiative-running.png"),
      });

      await page.goto("/mission-control");
      await expect(page.getByTestId("mission-initiative")).toBeVisible({ timeout: 30_000 });
      await expect(
        page.getByTestId("mission-needs-you").getByText("Publish Pix Automatico v2 contract and types"),
      ).toHaveCount(0);
      await page.evaluate(() => window.scrollTo(0, 0));
      await expect(page.getByRole("heading", { name: "Mission Control" })).toBeVisible();
      await expect(page.getByTestId("mission-initiative")).toBeVisible();
      await page.screenshot({
        path: path.join(shotDir, "05-mission-control-initiative.png"),
      });
    } finally {
      rmSync(hold, { force: true });
      const leftover = await request.get(`${env.apiUrl}/api/initiatives`);
      if (leftover.ok()) {
        const rows = (await leftover.json()) as { id: string; status: string }[];
        for (const row of rows) {
          if (row.status !== "canceled" && row.status !== "done") {
            await request.post(`${env.apiUrl}/api/initiatives/${row.id}/cancel`, {
              data: { confirmed: true },
            });
          }
        }
      }
      for (const id of ["sansys-shared", "sansys-pay", "sansys-agency"]) {
        await request.delete(`${env.apiUrl}/api/projects/${id}`);
      }
    }
  });
});
