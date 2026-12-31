import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, createBoardCard, seedEnglishUi } from "./helpers";

let env: E2EEnv;
const RUN_ID = "run-perf-smoke";

function cardDto(index: number) {
  return {
    id: `perf-card-${index}`,
    human_id: `ES-${index}`,
    title: `Perf card ${index}`,
    description: "",
    card_size: "small",
    stage: "specify",
    sprint_id: null,
    spec_dir: `.code/specs/perf-card-${index}`,
    approved_gates: [],
    owner_handle: null,
    label_ids: [],
    board_column: "waiting",
    needs_you_reason: null,
    stages: [{ stage: "specify", progress: "current" }],
    pending_approval_count: 0,
    agent_profile_slug: null,
    labels: [],
  };
}

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("IDE performance smoke", () => {
  test("sidebar with 5,000 cards stays virtualized and responsive", async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.route(`**/api/projects/${env.projectId}/board/projection**`, async (route) => {
      const cards = Array.from({ length: 5000 }, (_, index) => cardDto(index + 1));
      await route.fulfill({
        json: {
          project_id: env.projectId,
          cards,
          agent_working_count: 0,
          agent_working_limit: 4,
          needs_you_count: 0,
          column_counts: [
            { column: "needs_you", count: 0 },
            { column: "working", count: 0 },
            { column: "waiting", count: 5000 },
            { column: "in_review", count: 0 },
            { column: "done", count: 0 },
          ],
        },
      });
    });
    const started = Date.now();
    await activateSampleProjectFromHub(page);
    await expect(page.getByTestId("workspace-sidebar")).toBeVisible({ timeout: 15_000 });
    const more = page.getByRole("button", { name: /Show \d+ more/ });
    if (await more.isVisible().catch(() => false)) {
      await more.click();
    }
    await expect(page.getByTestId("workspace-card-perf-card-1")).toBeVisible({ timeout: 10_000 });
    const elapsed = Date.now() - started;
    expect(elapsed).toBeLessThan(12_000);
    const rendered = await page.locator("[data-testid='workspace-sidebar'] button").count();
    expect(rendered).toBeLessThan(400);
    await page.getByTestId("workspace-sidebar").locator(".overflow-auto").evaluate((node) => {
      node.scrollTop = node.scrollHeight;
    });
    await expect(page.getByTestId("workspace-sidebar")).toBeVisible();
  });

  test("transcript with 2,000 events stays virtualized", async ({ page, request }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    const title = `Perf transcript ${Date.now()}`;
    await createBoardCard(page, title);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: title })).toBeVisible({
      timeout: 10_000,
    });
    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    const body = (await board.json()) as { cards: { id: string; title: string }[] };
    const cardId = body.cards.find((card) => card.title === title)?.id;
    expect(cardId).toBeTruthy();

    const events = Array.from({ length: 2000 }, (_, index) => ({
      id: `evt-${index}`,
      parent_id: null,
      kind: { type: "reasoning", text: `Thought ${index}` },
      state: "completed",
      output: "",
      request: null,
      started_at_unix_ms: index,
      finished_at_unix_ms: index + 10,
    }));

    await page.route(`**/api/projects/${env.projectId}/cards/${cardId}/runs`, async (route) => {
      if (route.request().method() === "GET") {
        await route.fulfill({
          json: {
            id: RUN_ID,
            card_id: cardId,
            conversation_id: null,
            stage: "implement",
            provider_slug: "claude_code",
            status: "running",
            takes_answers: true,
            waits_for_person: false,
            started_at_unix_ms: 1,
            finished_at_unix_ms: null,
          },
        });
        return;
      }
      await route.continue();
    });
    await page.route(`**/api/projects/${env.projectId}/runs/${RUN_ID}/stream`, async (route) => {
      await route.fulfill({
        status: 200,
        headers: { "content-type": "text/event-stream", "cache-control": "no-cache" },
        body: `event: agent_run\ndata: ${JSON.stringify({
          kind: "output",
          output: {
            run: {
              id: RUN_ID,
              card_id: cardId,
              conversation_id: null,
              stage: "implement",
              provider_slug: "claude_code",
              status: "running",
              takes_answers: true,
              waits_for_person: false,
              started_at_unix_ms: 1,
              finished_at_unix_ms: null,
            },
            items: events,
            usage: {
              input_tokens: null,
              cached_input_tokens: null,
              output_tokens: null,
              reasoning_tokens: null,
              cost_usd: null,
              coverage: "unavailable",
            },
            context: null,
            limit: null,
            model: null,
            raw: "",
            failure: null,
          },
        })}\n\n`,
      });
    });

    const started = Date.now();
    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide-transcript")).toBeVisible({ timeout: 15_000 });
    expect(Date.now() - started).toBeLessThan(12_000);
    const rows = await page.getByTestId("chat-ide-thought").count();
    expect(rows).toBeLessThan(80);
  });
});
