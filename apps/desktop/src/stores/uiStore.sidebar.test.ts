import { beforeEach, describe, expect, it } from "vitest";
import { useUiStore } from "@/stores/uiStore";

describe("uiStore sidebar persistence", () => {
  beforeEach(() => {
    useUiStore.setState({
      sidebarMode: "expanded",
      sidebarGroupsCollapsed: { delivery: false, engineering: false, workspace: false },
      hiddenSidebarNavItemIds: [],
      navCollapsed: false,
    });
  });

  it("maps rail mode to legacy navCollapsed", () => {
    useUiStore.getState().setSidebarMode("rail");
    expect(useUiStore.getState().sidebarMode).toBe("rail");
    expect(useUiStore.getState().navCollapsed).toBe(true);
  });

  it("refuses to hide pinned navigation items", () => {
    useUiStore.getState().hideSidebarNavItem("board");
    expect(useUiStore.getState().hiddenSidebarNavItemIds).toEqual([]);
    useUiStore.getState().hideSidebarNavItem("changes");
    expect(useUiStore.getState().hiddenSidebarNavItemIds).toEqual(["changes"]);
    useUiStore.getState().showSidebarNavItem("changes");
    expect(useUiStore.getState().hiddenSidebarNavItemIds).toEqual([]);
  });

  it("toggles group collapse state independently", () => {
    useUiStore.getState().toggleSidebarGroup("engineering");
    expect(useUiStore.getState().sidebarGroupsCollapsed.engineering).toBe(true);
    useUiStore.getState().setSidebarGroupCollapsed("engineering", false);
    expect(useUiStore.getState().sidebarGroupsCollapsed.engineering).toBe(false);
  });
});
