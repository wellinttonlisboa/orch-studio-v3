import { describe, expect, it } from "vitest";
import { isStackedShellPath, railItemIsActive, railRouteOf } from "@/domain/navigation/railActive";

describe("railActive", () => {
  it("treats a card, file, git, and session path as stacked", () => {
    expect(isStackedShellPath("/board/card-1")).toBe(true);
    expect(isStackedShellPath("/file")).toBe(true);
    expect(isStackedShellPath("/git")).toBe(true);
    expect(isStackedShellPath("/board")).toBe(false);
    expect(isStackedShellPath("/workspaces")).toBe(false);
  });

  it("does not give Board the card path", () => {
    expect(railRouteOf("/board")).toBe("/board");
    expect(railRouteOf("/board/card-1")).toBeNull();
    expect(railRouteOf("/workspaces")).toBe("/workspaces");
  });

  it("keeps a single rail item current when a card is open", () => {
    expect(railItemIsActive("/workspaces", "/board/card-1", "/workspaces")).toBe(true);
    expect(railItemIsActive("/board", "/board/card-1", "/workspaces")).toBe(false);
    expect(railItemIsActive("/board", "/board/card-1", "/board")).toBe(true);
    expect(railItemIsActive("/workspaces", "/board/card-1", "/board")).toBe(false);
    expect(railItemIsActive("/board", "/board", "/workspaces")).toBe(true);
    expect(railItemIsActive("/workspaces", "/board", "/board")).toBe(false);
  });
});
