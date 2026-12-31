import { describe, expect, it } from "vitest";
import { catalogBoardColumn } from "@/presentation/features/board/catalogBoardColumn";

describe("catalogBoardColumn", () => {
  it("maps Compozy columns onto the catalog StatusPill tokens", () => {
    expect(catalogBoardColumn("needs_you")).toBe("you");
    expect(catalogBoardColumn("working")).toBe("agent");
    expect(catalogBoardColumn("waiting")).toBe("waiting");
    expect(catalogBoardColumn("in_review")).toBe("homolog");
    expect(catalogBoardColumn("done")).toBe("done");
  });
});
