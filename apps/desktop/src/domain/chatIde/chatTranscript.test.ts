import { describe, expect, it } from "vitest";
import type { AgentItem } from "@/domain/agentRun/agentRun";
import {
  chatRows,
  compactTokens,
  planChecklist,
  readTargets,
  testsPassed,
  thoughtSummary,
} from "@/domain/chatIde/chatTranscript";

function item(partial: Partial<AgentItem> & Pick<AgentItem, "id" | "kind">): AgentItem {
  return {
    parentId: null,
    state: "completed",
    output: "",
    request: null,
    startedAtUnixMs: 0,
    finishedAtUnixMs: 1000,
    ...partial,
  };
}

describe("chat transcript", () => {
  it("groups reads, keeps thinking, and places the plan before the approval", () => {
    const rows = chatRows(
      [
        item({ id: "t", kind: { type: "reasoning", text: "Checked invariants\nmore" } }),
        item({ id: "r", kind: { type: "file_read", path: "src/PixRetryPolicy.java" } }),
        item({ id: "s", kind: { type: "search", query: 'grep "X-Idempotency-Key"' } }),
        item({
          id: "a",
          kind: { type: "command", command: "git fetch", exitCode: null },
          state: "in_progress",
          request: {
            ask: { type: "permission", reason: "", forRun: { type: "none" } },
            askedAtUnixMs: 1,
            answer: null,
          },
        }),
      ],
      true,
    );
    expect(rows.map((row) => row.type)).toEqual(["thought", "read", "plan", "approval"]);
    expect(thoughtSummary("Checked invariants\nmore")).toBe("Checked invariants");
    expect(readTargets(rows[1]?.type === "read" ? rows[1].items : [])).toEqual([
      "PixRetryPolicy.java",
      'grep "X-Idempotency-Key"',
    ]);
  });

  it("prefers card tasks for the execution plan", () => {
    const list = planChecklist(
      [
        {
          id: "T1",
          title: "Outbox retry event schema",
          phase: null,
          parallel: false,
          checked: true,
          lineIndex: 0,
          parts: [],
          guidance: "",
        },
        {
          id: "T2",
          title: "Document header",
          phase: null,
          parallel: false,
          checked: false,
          lineIndex: 1,
          parts: [],
          guidance: "",
        },
      ],
      [{ text: "ignored", state: "pending" }],
    );
    expect(list).toEqual([
      { text: "Outbox retry event schema", done: true, active: false },
      { text: "Document header", done: false, active: true },
    ]);
    expect(testsPassed("[INFO] Tests run: 14, Failures: 0")).toBe(14);
    expect(compactTokens(128_000)).toBe("128k");
  });
});
