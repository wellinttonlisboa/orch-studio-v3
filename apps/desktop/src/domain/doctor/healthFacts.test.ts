import { describe, expect, it } from "vitest";
import type { DoctorCheck } from "@/domain/doctor/doctorCheck";
import { agentsFound, healthFacts, problemsOf, waitingChecks } from "@/domain/doctor/healthFacts";

const check = (id: string, own: Partial<DoctorCheck> = {}): DoctorCheck => ({
  id,
  category: "workspace",
  severity: "pass",
  ...own,
});

describe("health of a project", () => {
  it("puts together what tells of the same thing, and leaves out what did not pass", () => {
    const facts = healthFacts([
      check("git_cli"),
      check("project_constitution", { severity: "warn" }),
      check("agents_md"),
      check("project_writable"),
      check("project_directory"),
    ]);
    expect(facts.map(({ id, checks }) => [id, checks.map((own) => own.id)])).toEqual([
      ["folder", ["project_directory", "project_writable"]],
      ["rules", ["agents_md"]],
      ["computer", ["git_cli"]],
    ]);
  });

  it("tells the agents apart, and the worst problems first", () => {
    const checks = [
      check("project_git", { severity: "warn" }),
      check("agents_md", { severity: "fail" }),
      check("agent_codex", { category: "agents", detail: "1.0 (Codex)", subtitle: "/bin/codex" }),
    ];
    expect(agentsFound(checks)).toEqual([{ slug: "codex", version: "1.0", path: "/bin/codex" }]);
    expect(problemsOf(checks).map((own) => own.id)).toEqual(["agents_md", "project_git"]);
    expect(waitingChecks(checks).map((own) => own.id)).toEqual(["project_git", "agents_md"]);
  });
});
