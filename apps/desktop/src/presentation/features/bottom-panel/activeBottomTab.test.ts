import { describe, expect, it } from "vitest";
import { activeBottomTab } from "@/presentation/features/bottom-panel/activeBottomTab";

const page = { ids: ["output", "runs"], first: "runs" };

describe("activeBottomTab", () => {
  it("keeps what the person picked while it exists", () => {
    const terminal = { type: "terminal", id: "a" } as const;
    expect(activeBottomTab(terminal, ["a", "b"], page)).toEqual(terminal);
    const view = { type: "page", id: "output" } as const;
    expect(activeBottomTab(view, ["a"], page)).toEqual(view);
  });

  it("goes to the last terminal when the picked one is closed", () => {
    expect(activeBottomTab({ type: "terminal", id: "x" }, ["a", "b"], page)?.id).toBe("b");
    expect(activeBottomTab({ type: "terminal", id: "x" }, [], page)?.id).toBe("runs");
  });

  it("goes to a terminal when the page of the view is gone", () => {
    const view = { type: "page", id: "output" } as const;
    expect(activeBottomTab(view, ["a"], null)).toEqual({ type: "terminal", id: "a" });
    expect(activeBottomTab(view, [], null)).toBeNull();
  });
});
