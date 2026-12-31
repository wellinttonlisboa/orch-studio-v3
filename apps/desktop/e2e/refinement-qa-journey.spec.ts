import { expect, test } from "@playwright/test";
import { loadE2EEnv, type E2EEnv } from "./env";
import {
  activateSampleProjectFromHub,
  createBoardCard,
  ensureEnglishUi,
  ensureServerEnglishSettings,
  revealBoardCards,
  seedEnglishUi,
} from "./helpers";

let env: E2EEnv;

test.beforeAll(async ({ request }) => {
  env = loadE2EEnv();
  await ensureServerEnglishSettings(request, env.apiUrl);
});

test.describe("Refinement Q&A journey", () => {
  test.beforeEach(async ({ page }) => {
    await seedEnglishUi(page, env.projectId);
    await page.goto("/");
    await ensureEnglishUi(page, env.projectId);
    await activateSampleProjectFromHub(page);
  });

  test("answers a clarifying question in refinement tab", async ({ page, request }) => {
    const uniqueTitle = `Refinement E2E ${Date.now()}`;
    await page.goto("/board");
    await createBoardCard(page, uniqueTitle);
    await page.getByTestId("board-create-card").click();
    await revealBoardCards(page);
    await expect(page.getByTestId("kanban-card").filter({ hasText: uniqueTitle })).toBeVisible({
      timeout: 15_000,
    });

    const board = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/board`);
    const body = (await board.json()) as { cards: { id: string; title: string }[] };
    const card = body.cards.find((item) => item.title === uniqueTitle);
    expect(card).toBeTruthy();
    const cardId = card?.id ?? "";

    const ask = await request.post(`${env.apiUrl}/api/projects/${env.projectId}/questions`, {
      data: {
        card_id: cardId,
        prompt: "Which authentication method?",
        choices: [
          { id: "oauth", label: "OAuth" },
          { id: "api-key", label: "API key" },
        ],
        blocking: true,
      },
    });
    expect(ask.ok()).toBeTruthy();

    await page.goto(`/board/${cardId}?tab=refine`);
    await expect(page.getByTestId("card-journey")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("card-refinement-qa")).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId("refinement-question")).toBeVisible({ timeout: 15_000 });

    await page.getByTestId("refinement-option-oauth").click();
    await page.getByTestId("refinement-submit-answer").click();

    const answer = async () => {
      const questions = await request.get(`${env.apiUrl}/api/projects/${env.projectId}/questions`);
      const listed = (await questions.json()) as { card_id: string; answer: string | null }[];
      return listed.find((item) => item.card_id === cardId)?.answer;
    };
    await expect.poll(answer).toBe("OAuth");
  });
});