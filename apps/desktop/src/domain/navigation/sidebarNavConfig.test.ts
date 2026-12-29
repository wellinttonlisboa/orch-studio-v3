import { describe, expect, it } from "vitest";
import { navItemsFor, pageNeedsProject } from "@/domain/navigation/sidebarNavConfig";

describe("navigation without a project", () => {
  it("has only what works without one", () => {
    expect(navItemsFor(false).map((own) => own.id)).toEqual([
      "home",
      "missionControl",
      "projects",
      "agents",
      "mcp",
      "automations",
      "doctor",
      "settings",
    ]);
    expect(navItemsFor(true).length).toBeGreaterThan(7);
  });

  it("knows the pages of a project", () => {
    expect(["/board", "/board/c1", "/knowledge"].every(pageNeedsProject)).toBe(true);
    expect(
      ["/", "/mission-control", "/projects", "/settings", "/boards"].some(pageNeedsProject),
    ).toBe(false);
  });
});
