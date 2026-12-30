import { describe, expect, it } from "vitest";
import { healthIssuesOf } from "@/domain/doctor/healthIssuesOf";

describe("healthIssuesOf", () => {
  it("counts each fail and warn, the same findings the Inbox lists", () => {
    expect(
      healthIssuesOf([
        { id: "git_cli", category: "toolchain", severity: "pass" },
        { id: "no_agent", category: "agents", severity: "fail" },
        { id: "project_git", category: "git", severity: "warn" },
        { id: "project_folder", category: "workspace", severity: "fail" },
        { id: "agents_md", category: "workspace", severity: "fail" },
      ]),
    ).toBe(4);
  });

  it("is zero when every check passed", () => {
    expect(healthIssuesOf([{ id: "project_git", category: "git", severity: "pass" }])).toBe(0);
  });
});
