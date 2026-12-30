import { describe, expect, it } from "vitest";
import { collectNeedsYouAcrossProjects } from "@/domain/needsYou/collectNeedsYouAcrossProjects";
import { collectNeedsYouItems } from "@/domain/needsYou/collectNeedsYouItems";
import { missionControlAllCount } from "@/presentation/features/mission-control/missionControlCounts";

describe("missionControlAllCount", () => {
  it("equals running + needs you + queued + finished today", () => {
    expect(missionControlAllCount({ running: 3, needs: 1, queued: 1, finished: 3 })).toBe(8);
  });

  it("is not the number of registered projects", () => {
    const inbox = collectNeedsYouItems({
      cards: [],
      checks: [
        { id: "project_git", category: "git", severity: "warn" },
        { id: "project_folder", category: "workspace", severity: "fail" },
        { id: "agents_md", category: "workspace", severity: "fail" },
        { id: "no_agent", category: "agents", severity: "fail" },
      ],
      approvals: [],
      questions: [],
      attention: [],
      permissions: [],
    });
    const needs = collectNeedsYouAcrossProjects([
      {
        projectId: "folder",
        cards: [],
        checks: [
          { id: "project_git", category: "git", severity: "warn" },
          { id: "project_folder", category: "workspace", severity: "fail" },
          { id: "agents_md", category: "workspace", severity: "fail" },
          { id: "no_agent", category: "agents", severity: "fail" },
        ],
        approvals: [],
        questions: [],
        attention: [],
        permissions: [],
      },
    ]).length;
    expect(needs).toBe(inbox.length);
    expect(needs).toBe(4);
    expect(missionControlAllCount({ running: 0, needs, queued: 0, finished: 0 })).toBe(4);
  });
});
