import { describe, expect, it } from "vitest";
import { type CardChanges, outgoingWork } from "@/domain/mergeRequest/cardChanges";

const changes = (own: Partial<CardChanges>): CardChanges => ({
  sourceBranch: "feat/a",
  targetBranch: "main",
  commits: 1,
  commitsToSend: 0,
  commitsToBring: 0,
  files: [],
  ...own,
});
const file = (path: string, mayHaveSecret = false) =>
  ({ path, kind: "added", added: 1, removed: 0, mayHaveSecret }) as const;

describe("outgoingWork", () => {
  it("asks first for what blocks the rest", () => {
    const files = [file("a.ts"), file(".env", true)];
    expect(outgoingWork(changes({ commitsToBring: 1, files }))).toEqual({ kind: "bring" });
    expect(outgoingWork(changes({ commitsToSend: 2, files }))).toEqual({ kind: "files", count: 1 });
    expect(outgoingWork(changes({ commitsToSend: 2 }))).toEqual({ kind: "commits", count: 2 });
  });

  it("does not insist on what may have a credential", () => {
    expect(outgoingWork(changes({ files: [file(".env", true)] }))).toBeNull();
  });
});
