import { describe, expect, it } from "vitest";
import type { AgentRunSnapshot } from "@/domain/agentRun/agentRun";
import {
  type AgentSession,
  groupSessionsByDay,
  sessionState,
  sessionTurns,
  titleOfMessage,
} from "@/domain/agentSession/agentSession";

const session = (own: Partial<AgentSession>): AgentSession => ({
  id: "s",
  projectId: "p",
  title: "t",
  providerSlug: "codex",
  permission: "approval_required",
  copyBranch: null,
  canSumUp: false,
  queue: [],
  status: "idle",
  messages: [],
  run: null,
  createdAtUnixMs: 0,
  updatedAtUnixMs: 0,
  ...own,
});

const message = (role: string, content: string, runId: string | null = null) => ({
  role,
  content,
  createdAtUnixMs: 0,
  runId,
  attachments: [],
  recalled: [],
});

describe("sessionState", () => {
  it("tells who waits for whom", () => {
    const run = { waitsForPerson: true } as AgentRunSnapshot;
    expect(sessionState(session({ status: "running", run }))).toBe("waiting");
    const working = { waitsForPerson: false } as AgentRunSnapshot;
    expect(sessionState(session({ status: "running", run: working }))).toBe("working");
    expect(sessionState(session({ status: "failed" }))).toBe("failed");
    expect(sessionState(session({ status: "completed" }))).toBe("idle");
  });
});

describe("titleOfMessage", () => {
  it("keeps the first line and cuts between words", () => {
    expect(titleOfMessage("  Swap the   date library\nand run the tests")).toBe(
      "Swap the date library",
    );
    const title = titleOfMessage("word ".repeat(30));
    expect(title.length).toBeLessThanOrEqual(61);
    expect(title).toMatch(/word…$/);
  });
});

describe("sessionTurns", () => {
  it("pairs each question with its answer", () => {
    const turns = sessionTurns([
      message("user", "one", "r1"),
      message("assistant", "first", "r1"),
      message("user", "two", "r2"),
      message("user", "three", "r3"),
      message("assistant", "third", "r3"),
    ]);
    expect(turns.map(({ question, runId, answer }) => [question, runId, answer])).toEqual([
      ["one", "r1", "first"],
      ["two", "r2", null],
      ["three", "r3", "third"],
    ]);
  });
});

describe("groupSessionsByDay", () => {
  it("puts the newest first, by day", () => {
    const now = new Date(2026, 2, 10, 9).getTime();
    const at = (day: number, hour: number) => new Date(2026, 2, day, hour).getTime();
    const groups = groupSessionsByDay(
      [
        session({ id: "older", updatedAtUnixMs: at(1, 9) }),
        session({ id: "dawn", updatedAtUnixMs: at(10, 0) }),
        session({ id: "night", updatedAtUnixMs: at(9, 23) }),
        session({ id: "now", updatedAtUnixMs: at(10, 8) }),
        session({ id: "week", updatedAtUnixMs: at(8, 23) }),
      ],
      now,
    );
    expect(groups.map(({ day, sessions }) => [day, sessions.map((own) => own.id)])).toEqual([
      ["today", ["now", "dawn"]],
      ["yesterday", ["night"]],
      ["week", ["week"]],
      ["older", ["older"]],
    ]);
  });
});
