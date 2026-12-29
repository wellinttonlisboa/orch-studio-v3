import { describe, expect, it } from "vitest";
import {
  type CopyMerge,
  changedMeanwhile,
  decidedOf,
  linesOf,
  type MergeConflict,
  toCheck,
} from "@/domain/agentSession/copyMerge";

const lines = (id: string): MergeConflict => ({
  id,
  line: 1,
  above: "",
  before: "b\n",
  project: "p",
  conversation: "c\n",
  below: "",
});
const proposal = { id: "b", answer: { type: "text", text: "x\n" }, why: "" } as const;
const merge: CopyMerge = {
  alone: [],
  conflicts: [
    { path: "a.ts", lines: [lines("a"), lines("b")], whole: null },
    {
      path: "a.png",
      lines: [],
      whole: { id: "w", projectBytes: 1, conversationBytes: null },
    },
  ],
  work: {
    asked: ["b"],
    proposals: [proposal],
    choices: [{ id: "a", answer: { type: "both" } }],
  },
};

describe("joining a copy with its project", () => {
  it("counts what was decided, and what the person has to check", () => {
    expect(decidedOf(merge.conflicts, merge.work)).toEqual({ all: 3, decided: 1 });
    expect(toCheck(merge)).toEqual(["b"]);
    expect(changedMeanwhile(merge)).toBe(false);
    const work = { ...merge.work, choices: [{ id: "old", answer: { type: "both" } as const }] };
    expect(changedMeanwhile({ ...merge, work })).toBe(true);
  });

  it("shows the lines that stay", () => {
    expect(linesOf(lines("a"), { type: "both" }, null)).toBe("p\nc\n");
    expect(linesOf(lines("b"), { type: "proposed" }, proposal)).toBe("x\n");
  });
});
