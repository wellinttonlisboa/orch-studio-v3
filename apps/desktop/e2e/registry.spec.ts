import { expect, test } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { mkdtemp, mkdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadE2EEnv } from "./env";
import { seedEnglishUi } from "./helpers";

function git(cwd: string, args: string[]) {
  execFileSync("git", args, {
    cwd,
    env: {
      ...process.env,
      GIT_AUTHOR_NAME: "Registry E2E",
      GIT_AUTHOR_EMAIL: "registry@code-studio.test",
      GIT_COMMITTER_NAME: "Registry E2E",
      GIT_COMMITTER_EMAIL: "registry@code-studio.test",
    },
  });
}

async function seedBareRegistry(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "cs-registry-e2e-"));
  const work = join(root, "work");
  const bare = join(root, "org.git");
  await mkdir(join(work, "skills", "architecture-ddd"), { recursive: true });
  await writeFile(join(work, "registry.toml"), 'name = "Org registry"\nversion = "1.0.0"\n');
  await writeFile(
    join(work, "skills", "architecture-ddd", "SKILL.md"),
    "---\nslug: architecture-ddd\nversion: 1.0.0\ndescription: Keep domain logic independent of infrastructure\n---\nBody\n",
  );
  git(work, ["init", "-b", "main"]);
  git(work, ["add", "."]);
  git(work, ["commit", "-m", "seed"]);
  git(work, ["tag", "v1.0.0"]);
  git(root, ["clone", "--bare", work, bare]);
  return bare;
}

test("registry page lists a local registry and opens the sync sheet", async ({
  page,
  request,
}) => {
  const env = loadE2EEnv();
  const url = await seedBareRegistry();
  const listed = await request.get(`${env.apiUrl}/api/registry`);
  expect(listed.ok(), await listed.text()).toBe(true);
  const existing = (await listed.json()) as { layer: string }[];
  if (!existing.some((item) => item.layer === "organization")) {
    const added = await request.post(`${env.apiUrl}/api/registry`, {
      data: {
        url,
        git_ref: "v1.0.0",
        layer: "organization",
        project_id: env.projectId,
        name: "Organization registry",
      },
    });
    expect(added.ok(), await added.text()).toBe(true);
  }

  await seedEnglishUi(page, env.projectId);
  await page.goto("/registry");
  await expect(page.getByTestId("registry-title")).toHaveText("Registry");
  await expect(page.getByTestId("registry-card-organization")).toBeVisible();
  await expect(page.getByText("architecture-ddd")).toBeVisible();
  await expect(page.getByText("Organization").first()).toBeVisible();

  await page.getByTestId("registry-sync").click();
  await expect(page.getByTestId("registry-sync-sheet")).toBeVisible();
  await expect(page.getByText("Review registry sync")).toBeVisible();
  await page.getByRole("contentinfo").getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("registry-sync-sheet")).toBeHidden();
});
