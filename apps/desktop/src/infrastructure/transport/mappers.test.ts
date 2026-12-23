import { describe, expect, it } from "vitest";
import { parseCardStatus } from "@/domain/board/cardStatus";
import { mapBoardCard } from "@/infrastructure/transport/mappers/boardMapper";
import { mapGitChangedFile } from "@/infrastructure/transport/mappers/gitMapper";

describe("parseCardStatus", () => {
  it("accepts stable wire tokens", () => {
    expect(parseCardStatus("in_progress")).toBe("in_progress");
    expect(parseCardStatus("done")).toBe("done");
  });

  it("rejects unknown tokens", () => {
    expect(parseCardStatus("todo")).toBeNull();
  });
});

describe("mapBoardCard", () => {
  it("maps DTO fields to domain card", () => {
    const card = mapBoardCard({ id: "c1", title: "Ship slice", status: "blocked" });
    expect(card).toEqual({ id: "c1", title: "Ship slice", status: "blocked" });
  });
});

describe("mapGitChangedFile", () => {
  it("falls back modified for unknown kinds", () => {
    const file = mapGitChangedFile({ path: "src/a.ts", kind: "unknown" });
    expect(file.kind).toBe("modified");
  });
});
