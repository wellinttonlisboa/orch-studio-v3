import { expect, it } from "vitest";
import "@/i18n";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import i18n from "@/i18n";
import { runLine } from "@/presentation/features/home/runLine";

const t = i18n.t.bind(i18n);

function work(
  partial: Partial<WorkingAgent> & { cardId: string | null; stage: string | null },
): WorkingAgent {
  return {
    conversationId: partial.cardId ? null : "talk",
    projectId: "shop",
    projectName: "Shop",
    title: "Work",
    inProjectFolder: partial.inProjectFolder ?? true,
    doing: partial.doing ?? null,
    run: {
      id: "r",
      cardId: partial.cardId,
      stage: partial.stage,
      providerSlug: "claude_code",
      status: "running",
      takesAnswers: true,
      waitsForPerson: false,
      startedAtUnixMs: 1,
      finishedAtUnixMs: null,
    },
  };
}

it("names a card by its stage and where it works", () => {
  expect(runLine(work({ cardId: "c", stage: "review", inProjectFolder: true }), t)).toBe(
    "Card · Testing · In project folder",
  );
});

it("names a chat that only reads", () => {
  expect(runLine(work({ cardId: null, stage: null, inProjectFolder: false }), t)).toBe(
    "Chat · Read-only",
  );
});

it("names a chat that is reading files", () => {
  expect(
    runLine(work({ cardId: null, stage: null, inProjectFolder: false, doing: "reading_files" }), t),
  ).toBe("Chat · Reading files · Read-only");
});
