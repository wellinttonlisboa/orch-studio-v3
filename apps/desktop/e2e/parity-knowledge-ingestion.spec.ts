import { expect, test } from "@playwright/test";
import { copyFileSync, mkdirSync, rmSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;
const desktopRoot = path.dirname(fileURLToPath(import.meta.url));
const projectDir = path.join(desktopRoot, ".data/sample-project");
const fixtures = path.join(desktopRoot, "../../../crates/infrastructure/tests/fixtures/documents");

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("parity knowledge ingestion", () => {
  test("PDF and Word documents stay readable from the Knowledge documents tab", async ({
    page,
    request,
  }) => {
    const docs = path.join(projectDir, "docs");
    mkdirSync(docs, { recursive: true });
    copyFileSync(path.join(fixtures, "manual.pdf"), path.join(docs, "manual.pdf"));
    copyFileSync(path.join(fixtures, "contract.docx"), path.join(docs, "contract.docx"));

    const saved = await request.put(`${env.apiUrl}/api/projects/${env.projectId}/knowledge/documents`, {
      data: { paths: ["docs"] },
    });
    expect(saved.ok()).toBeTruthy();

    let documents = 0;
    for (let attempt = 0; attempt < 40; attempt += 1) {
      const listed = await request.get(
        `${env.apiUrl}/api/projects/${env.projectId}/knowledge/documents`,
      );
      expect(listed.ok()).toBeTruthy();
      const body = (await listed.json()) as {
        sources: { path: string; documents: number; waiting: number }[];
      };
      const source = body.sources.find((own) => own.path === "docs");
      documents = source?.documents ?? 0;
      if (documents >= 2 && (source?.waiting ?? 1) === 0) {
        break;
      }
      await new Promise((resolve) => setTimeout(resolve, 250));
    }
    expect(documents).toBeGreaterThanOrEqual(2);

    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/knowledge");
    await page.getByTestId("knowledge-tab-documents").click();
    await expect(page.getByTestId("knowledge-documents")).toBeVisible();
    await expect(page.getByText("docs")).toBeVisible();

    await request.put(`${env.apiUrl}/api/projects/${env.projectId}/knowledge/documents`, {
      data: { paths: [] },
    });
    rmSync(docs, { recursive: true, force: true });
  });
});
