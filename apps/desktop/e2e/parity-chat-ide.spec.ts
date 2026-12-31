import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import { activateSampleProjectFromHub, seedEnglishUi } from "./helpers";

let env: E2EEnv;

const RUN_ID = "run-chat-ide";
const ATTENTION_ID = "attn-chat-ide";
const ATTENTION_TITLE = "Chat IDE agent request";

function usage() {
  return {
    input_tokens: null,
    cached_input_tokens: null,
    output_tokens: null,
    reasoning_tokens: null,
    cost_usd: null,
    coverage: "unavailable",
  };
}

function snapshot(cardId: string, waiting: boolean, status = "running") {
  return {
    id: RUN_ID,
    card_id: cardId,
    conversation_id: null,
    stage: "implement",
    provider_slug: "claude_code",
    status,
    takes_answers: true,
    waits_for_person: waiting,
    started_at_unix_ms: 1,
    finished_at_unix_ms: status === "running" ? null : 4000,
  };
}

function items(waiting: boolean) {
  return [
    {
      id: "thought",
      parent_id: null,
      kind: { type: "reasoning", text: "Checked OutboxDispatcher idempotency invariants" },
      state: "completed",
      output: "",
      request: null,
      started_at_unix_ms: 0,
      finished_at_unix_ms: 4200,
    },
    {
      id: "read",
      parent_id: null,
      kind: { type: "file_read", path: "src/PixRetryPolicy.java" },
      state: "completed",
      output: "",
      request: null,
      started_at_unix_ms: 0,
      finished_at_unix_ms: 200,
    },
    {
      id: "search",
      parent_id: null,
      kind: { type: "search", query: 'grep "X-Idempotency-Key"' },
      state: "completed",
      output: "",
      request: null,
      started_at_unix_ms: 200,
      finished_at_unix_ms: 400,
    },
    {
      id: "edit",
      parent_id: null,
      kind: {
        type: "file_change",
        files: [
          {
            path: "src/main/java/com/veolia/pay/pix/PixRetryPolicy.java",
            kind: "modified",
            added: 48,
            removed: 11,
            lines: [
              { kind: "removed", number: 32, text: "  public Duration nextDelay(int attempt) {" },
              {
                kind: "added",
                number: 32,
                text: "  public Duration nextDelay(int attempt, String idempotencyKey) {",
              },
            ],
          },
        ],
      },
      state: "completed",
      output: "",
      request: null,
      started_at_unix_ms: 400,
      finished_at_unix_ms: 800,
    },
    {
      id: "bash",
      parent_id: null,
      kind: { type: "command", command: "mvn test -Dtest=PixRetryPolicyTest", exit_code: 0 },
      state: "completed",
      output: "[INFO] Tests run: 14, Failures: 0, Errors: 0, Skipped: 0 -- Time elapsed: 2.08 s",
      request: null,
      started_at_unix_ms: 800,
      finished_at_unix_ms: 2900,
    },
    {
      id: "ask",
      parent_id: null,
      kind: {
        type: "command",
        command: "git fetch origin main && git rebase origin/main",
        exit_code: null,
      },
      state: waiting ? "in_progress" : "completed",
      output: "",
      request: {
        ask: { type: "permission", reason: "", for_run: { type: "none" } },
        asked_at_unix_ms: 1,
        answer: waiting ? null : { type: "allow_once" },
      },
      started_at_unix_ms: 2900,
      finished_at_unix_ms: waiting ? null : 3000,
    },
  ];
}

function output(cardId: string, waiting: boolean, status = "running") {
  return {
    run: snapshot(cardId, waiting, status),
    items: items(waiting),
    usage: usage(),
    context: { began_tokens: 0, used_tokens: 128_000, size_tokens: 200_000 },
    limit: null,
    model: "opus",
    raw: "",
    failure: null,
  };
}

function attention(cardId: string, waiting: boolean) {
  if (!waiting) {
    return [];
  }
  return [
    {
      id: ATTENTION_ID,
      project_id: env.projectId,
      card_id: cardId,
      subject_id: RUN_ID,
      kind: "agent_request",
      severity: "high",
      target_route: `/board/${cardId}`,
      target_tab: "live",
      title: ATTENTION_TITLE,
      created_at_unix_ms: 1,
      acknowledged_at_unix_ms: null,
    },
  ];
}

test.beforeAll(async () => {
  env = loadE2EEnv();
});

test.describe("parity chat ide", () => {
  test("tool cards, approval, stop, queue, mentions, slash, and model", async ({
    page,
    request,
  }) => {
    await seedEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
    await page.goto("/board");
    const title = `Chat IDE ${Date.now()}`;
    await page.getByTestId("board-new-card-title").fill(title);
    await page.getByTestId("board-create-card").click();
    await expect(page.getByTestId("kanban-card").filter({ hasText: title })).toBeVisible({
      timeout: 10_000,
    });
    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    const body = (await board.json()) as { cards: { id: string; title: string }[] };
    const cardId = body.cards.find((card) => card.title === title)?.id;
    expect(cardId).toBeTruthy();

    let waiting = true;
    let status = "running";
    const answers: string[] = [];
    await page.route(`**/api/projects/${env.projectId}/cards/${cardId}/runs`, async (route) => {
      if (route.request().method() === "GET") {
        await route.fulfill({ json: snapshot(cardId as string, waiting, status) });
        return;
      }
      await route.continue();
    });
    await page.route(`**/api/projects/${env.projectId}/runs/${RUN_ID}/stream`, async (route) => {
      await route.fulfill({
        status: 200,
        headers: { "content-type": "text/event-stream", "cache-control": "no-cache" },
        body: `event: agent_run\ndata: ${JSON.stringify({ kind: "output", output: output(cardId as string, waiting, status) })}\n\n`,
      });
    });
    await page.route(
      `**/api/projects/${env.projectId}/runs/${RUN_ID}/items/ask/answer`,
      async (route) => {
        answers.push(route.request().postData() ?? "");
        waiting = false;
        await route.fulfill({ json: {} });
      },
    );
    await page.route(`**/api/projects/${env.projectId}/cards/${cardId}/runs/stop`, async (route) => {
      status = "stopped";
      waiting = false;
      await route.fulfill({ json: snapshot(cardId as string, false, "stopped") });
    });
    await page.route("**/api/notifications/attention", async (route) => {
      await route.fulfill({ json: attention(cardId as string, waiting) });
    });
    await page.route(`**/api/projects/${env.projectId}/attention`, async (route) => {
      await route.fulfill({ json: attention(cardId as string, waiting) });
    });

    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("chat-ide-thought")).toBeVisible();
    await expect(page.getByTestId("chat-ide-read")).toBeVisible();
    await expect(page.getByTestId("chat-ide-edit")).toBeVisible();
    await expect(page.getByTestId("chat-ide-diff")).toBeVisible();
    await expect(page.getByText(/@@ -32,/)).toBeVisible();
    await expect(page.getByTestId("chat-ide-diff-line").first()).toBeVisible();
    await expect(page.getByText("public Duration nextDelay(int attempt, String idempotencyKey)")).toBeVisible();
    await expect(page.getByTestId("chat-ide-bash")).toBeVisible();
    await expect(page.getByText("Thought for 4.2s")).toBeVisible();
    await expect(page.getByTestId("chat-ide-header").getByTestId("chat-ide-context")).toContainText(
      "64%",
    );
    await expect(page.getByText("Read & Search")).toBeVisible();
    await page.getByTestId("chat-ide-thought").getByRole("button").click();
    await expect(
      page.getByTestId("chat-ide-thought").locator("p", {
        hasText: "Checked OutboxDispatcher idempotency invariants",
      }),
    ).toBeVisible();
    await page.getByTestId("chat-ide-read").getByRole("button").click();
    await expect(page.getByTestId("chat-ide-read").getByText("src/PixRetryPolicy.java")).toBeVisible();

    await expect(page.getByTestId("chat-ide-approval")).toBeVisible();
    await expect(page.getByTestId("chat-ide-streaming")).toBeVisible();
    await expect(page.getByTestId("needs-you-rail")).toBeVisible();
    await page.getByTestId("chat-ide-allow-once").click();
    expect(answers.length).toBe(1);
    await expect(page.getByTestId("chat-ide-approval")).toHaveCount(0, { timeout: 10_000 });
    await page.getByTestId("needs-you-rail").click();
    await expect(page.getByText(ATTENTION_TITLE)).toHaveCount(0);

    waiting = true;
    status = "running";
    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide-approval")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("needs-you-rail").click();
    const chooser = page.getByTestId("needs-you-popover");
    if (await chooser.isVisible().catch(() => false)) {
      await page.getByText(ATTENTION_TITLE).click();
    }
    await expect(page.getByTestId("chat-ide")).toBeVisible({ timeout: 15_000 });
    await expect(page).toHaveURL(/view=chat/);
    await expect(page.getByTestId("chat-ide-approval")).toBeVisible({ timeout: 15_000 });
    await page.getByTestId("chat-ide-allow-once").click();
    expect(answers.length).toBe(2);
    await expect(page.getByTestId("chat-ide-approval")).toHaveCount(0);
    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 15_000 });

    waiting = true;
    status = "running";
    await page.goto(`/board/${cardId}?view=chat`);
    await expect(page.getByTestId("chat-ide-stop")).toBeVisible({ timeout: 15_000 });

    await page.getByTestId("chat-ide-input").fill("first follow-up");
    await page.getByTestId("chat-ide-send").click();
    await page.getByTestId("chat-ide-input").fill("second follow-up");
    await page.getByTestId("chat-ide-send").click();
    await expect(page.getByTestId("chat-ide-queue-0")).toContainText("first follow-up");
    await expect(page.getByTestId("chat-ide-queue-1")).toContainText("second follow-up");

    await page.getByTestId("chat-ide-stop").click();
    await expect(page.getByTestId("chat-ide-stop")).toHaveCount(0, { timeout: 10_000 });

    waiting = true;
    status = "running";
    await page.goto(`/board/${cardId}?view=chat`);
    await page.getByTestId("chat-ide-files").click();
    await expect(page.getByTestId("chat-ide-mention")).toBeVisible();
    const first = page.getByTestId("chat-ide-mention").getByRole("option").first();
    await expect(first).toBeVisible({ timeout: 10_000 });
    const mention = (await first.innerText()).split("\n")[0] ?? "";
    await first.click();
    await expect(page.getByTestId("chat-ide-mention-chip")).toContainText(`@${mention.trim()}`);

    await page.getByTestId("chat-ide-commands").click();
    await expect(page.getByTestId("chat-ide-mention")).toBeVisible();
    await expect(
      page.getByTestId("chat-ide-mention").getByRole("option", { name: /\/review/ }),
    ).toBeVisible();
    await page.getByTestId("chat-ide-mention").getByRole("option", { name: /\/review/ }).click();
    await expect(page.getByTestId("chat-ide-input")).toContainText("/review");

    await page.getByTestId("chat-ide-model").click();
    await expect(page.getByPlaceholder("Search models")).toBeVisible();

    await page.goto(`/board/${cardId}`);
    await expect(page.getByTestId("card-journey")).toBeVisible();
  });
});
