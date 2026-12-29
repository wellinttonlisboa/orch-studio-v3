import type { DoctorCheck } from "@/domain/doctor/doctorCheck";

/** The checks that tell of the same thing, in the order that they show. */
const FACTS = {
  folder: ["project_directory", "project_writable"],
  git: ["project_git", "default_base_branch"],
  board: ["project_folder", "project_config"],
  rules: ["agents_md", "project_constitution"],
  mcp: ["project_mcp"],
  computer: ["git_cli", "workspace_writable"],
} as const;

export type HealthFactId = keyof typeof FACTS;
export type HealthFact = { id: HealthFactId; checks: DoctorCheck[] };

/** What passed, one thing at a time. The agents are apart. */
export function healthFacts(checks: DoctorCheck[]): HealthFact[] {
  const passed = checks.filter((own) => own.severity === "pass");
  return (Object.keys(FACTS) as HealthFactId[])
    .map((id) => ({
      id,
      checks: FACTS[id].flatMap((wanted) => passed.filter((own) => own.id === wanted)),
    }))
    .filter((fact) => fact.checks.length > 0);
}

const AGENT = "agent_";

/** The agents that this computer has. */
export function agentsFound(checks: DoctorCheck[]) {
  return checks
    .filter((own) => own.severity === "pass" && own.category === "agents")
    .map(({ id, detail, subtitle }) => ({
      slug: id.startsWith(AGENT) ? id.slice(AGENT.length) : id,
      // Some CLIs say their name after it.
      version: detail?.replace(/\s*\(.*\)$/, ""),
      path: subtitle,
    }));
}

/** What did not pass, the worst first. */
export function problemsOf(checks: DoctorCheck[]): DoctorCheck[] {
  return (["fail", "warn"] as const).flatMap((severity) =>
    checks.filter((own) => own.severity === severity),
  );
}

/** What did not pass, in the order the checks were reported. */
export function waitingChecks(checks: DoctorCheck[]): DoctorCheck[] {
  return checks.filter((own) => own.severity === "fail" || own.severity === "warn");
}
