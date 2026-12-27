import { describe, expect, it } from "vitest";
import type { FileDiff, HunkLine, ReviewThread } from "@/domain/mergeRequest/mergeRequestCode";
import { threadsInFile } from "@/domain/mergeRequest/threadsInFile";

const line = (
  kind: HunkLine["kind"],
  oldNumber: number | null,
  newNumber: number | null,
): HunkLine => ({ kind, oldNumber, newNumber, text: "a" });

const file: FileDiff = {
  path: "a.ts",
  previousPath: null,
  added: 1,
  removed: 1,
  leftOut: false,
  hunks: [
    [
      line("context", 20, 20),
      line("removed", 21, null),
      line("added", null, 21),
      line("context", 22, 22),
    ],
  ],
};
const thread = (id: string, oldLine: number | null, newLine: number | null, path = "a.ts") =>
  ({
    id,
    place: { path, oldLine, newLine },
    waits: true,
    resolved: false,
    notes: [],
  }) satisfies ReviewThread;

describe("threadsInFile", () => {
  it("puts each conversation under its line", () => {
    const own = threadsInFile(file, [
      thread("removed", 21, null),
      thread("last", 22, 22),
      thread("old", 90, 91),
      thread("other", null, 21, "b.ts"),
      { ...thread("general", null, null), place: null },
    ]);
    const parts = own.hunks[0]?.map((part) => [
      part.lines.length,
      part.threads.map(({ id }) => id),
    ]);
    expect(parts).toEqual([
      [2, ["removed"]],
      [2, ["last"]],
    ]);
    expect(own.outside.map(({ id }) => id)).toEqual(["old"]);
  });

  it("keeps the lines together without conversations", () => {
    expect(threadsInFile(file, []).hunks[0]).toEqual([{ lines: file.hunks[0], threads: [] }]);
  });
});
