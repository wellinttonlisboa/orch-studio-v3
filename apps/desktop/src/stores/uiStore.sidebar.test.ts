import { beforeEach, describe, expect, it } from "vitest";
import { useUiStore } from "@/stores/uiStore";

describe("uiStore sidebar persistence", () => {
  beforeEach(() => {
    useUiStore.setState({
      sidebarMode: "expanded",
    });
  });

  it("stores the rail and expanded sidebar modes", () => {
    useUiStore.getState().setSidebarMode("rail");
    expect(useUiStore.getState().sidebarMode).toBe("rail");
    useUiStore.getState().setSidebarMode("expanded");
    expect(useUiStore.getState().sidebarMode).toBe("expanded");
  });
});
