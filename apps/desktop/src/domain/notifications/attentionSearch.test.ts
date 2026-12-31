import { describe, expect, it } from "vitest";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { attentionSearch } from "@/domain/notifications/attentionSearch";

const item = (own: Partial<AttentionItem>): AttentionItem => ({
  id: "a1",
  projectId: "p",
  cardId: "c1",
  subjectId: "run-1",
  kind: "agent_request",
  severity: "high",
  targetRoute: "/board/c1",
  targetTab: "live",
  title: "Approval",
  createdAtUnixMs: 1,
  acknowledgedAtUnixMs: null,
  ...own,
});

describe("attentionSearch", () => {
  it("opens a card agent request on the Chat IDE approval", () => {
    expect(attentionSearch(item({}))).toEqual({ view: "chat", focus: "approval" });
  });

  it("keeps the journey tab of other card attention items", () => {
    expect(attentionSearch(item({ kind: "blocking_question", targetTab: "live" }))).toEqual({
      tab: "live",
    });
  });
});
