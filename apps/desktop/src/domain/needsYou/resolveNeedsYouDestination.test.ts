import { describe, expect, it } from "vitest";
import type { NeedsYouItem } from "@/domain/needsYou/needsYouItem";
import { resolveNeedsYouDestination } from "@/domain/needsYou/resolveNeedsYouDestination";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

const health = (checkId: string): NeedsYouItem => ({
  id: `health:${checkId}`,
  group: "health",
  checkId,
});

const approval = (cardId: string): NeedsYouItem => ({
  id: `board:approval:${cardId}`,
  group: "board",
  cardId,
  cardTitle: "Add login page",
  reason: "pending_approval",
});

const clarification = (cardId: string): NeedsYouItem => ({
  id: `board:clarification:${cardId}`,
  group: "board",
  cardId,
  cardTitle: "Clarify billing",
  reason: "unresolved_clarification",
});

const question = (cardId: string): NeedsYouItem => ({
  id: `conversations:${cardId}`,
  group: "conversations",
  cardId,
  cardTitle: "Set up project layout",
  questionId: `q-${cardId}`,
  prompt: "Which layout?",
});

const attention = (id: string): NeedsYouItem => ({
  id: `attention:${id}`,
  group: "attention",
  item: {
    id,
    projectId: "p",
    cardId: "c1",
    subjectId: null,
    kind: "failed_run",
    severity: "warn",
    targetRoute: "/board",
    targetTab: "live",
    title: "Run failed",
    createdAtUnixMs: 1,
    acknowledgedAtUnixMs: null,
  } satisfies AttentionItem,
});

const permission = (id: string): NeedsYouItem => ({
  id: `permissions:${id}`,
  group: "permissions",
  approvalId: id,
  target: "git push",
});

describe("resolveNeedsYouDestination", () => {
  it("does not choose a place while the sources are loading", () => {
    expect(resolveNeedsYouDestination([health("project_git")], true)).toEqual({ type: "loading" });
  });

  it("stays put when nothing waits", () => {
    expect(resolveNeedsYouDestination([], false)).toEqual({ type: "none" });
  });

  it("opens every health finding together, and one finding on its own", () => {
    expect(resolveNeedsYouDestination([health("project_git")], false)).toEqual({
      type: "healthProblems",
    });
    expect(resolveNeedsYouDestination([health("project_git"), health("agents_md")], false)).toEqual(
      { type: "healthProblems" },
    );
  });

  it("opens a single board item on the card, and several on the Needs you column", () => {
    expect(resolveNeedsYouDestination([approval("c1")], false)).toEqual({
      type: "boardCard",
      cardId: "c1",
      tab: "refine",
    });
    expect(resolveNeedsYouDestination([question("c2")], false)).toEqual({
      type: "boardCard",
      cardId: "c2",
      tab: "live",
    });
    expect(resolveNeedsYouDestination([clarification("c3")], false)).toEqual({
      type: "boardCard",
      cardId: "c3",
    });
    expect(resolveNeedsYouDestination([approval("c1"), clarification("c3")], false)).toEqual({
      type: "boardFocusYou",
    });
  });

  it("opens a single attention item, and the approvals banner for permissions", () => {
    expect(resolveNeedsYouDestination([attention("a1")], false)).toEqual({
      type: "attention",
      item: expect.objectContaining({ id: "a1" }),
    });
    expect(resolveNeedsYouDestination([permission("p1"), permission("p2")], false)).toEqual({
      type: "approvalsBanner",
    });
  });

  it("asks which place to open when the items do not share one", () => {
    expect(resolveNeedsYouDestination([health("project_git"), approval("c1")], false)).toEqual({
      type: "choose",
    });
    expect(resolveNeedsYouDestination([approval("c1"), question("c2")], false)).toEqual({
      type: "boardFocusYou",
    });
    expect(resolveNeedsYouDestination([attention("a1"), attention("a2")], false)).toEqual({
      type: "choose",
    });
  });
});
