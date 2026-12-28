export type AgentInstaller = "homebrew" | "npm" | "pnpm" | "bun" | "itself" | "unknown";

/** An update that the person asked for. One that worked is not kept: the new version tells it. */
export interface AgentUpdate {
  state: "waiting" | "running" | "failed";
  /** Only of one that failed. Its code is in the catalogs. */
  failure: { code: string; subject: string } | null;
  /** The end of what its command wrote. */
  output: string[];
}

/** How the version of a CLI stands. */
export interface AgentStanding {
  kind: string;
  installer: AgentInstaller;
  installed: string | null;
  /** Newest version that this installation can get. */
  latest: string | null;
  standing: "up_to_date" | "outdated" | "unknown";
  /** What updates it. */
  command: string | null;
  /** Whether the app runs the command, or only the person can. */
  updatesHere: boolean;
  /** How many agents work with it now. */
  atWork: number;
  update: AgentUpdate | null;
}

export interface AgentUpdates {
  /** When the versions were asked. Null when nobody was. */
  checkedAtUnixMs: number | null;
  agents: AgentStanding[];
}

/** What there is to say of a CLI: the update that was asked for comes before its version. */
export type AgentSituation = AgentUpdate["state"] | AgentStanding["standing"];

export function situationOf({ update, standing }: AgentStanding): AgentSituation {
  return update?.state ?? standing;
}

/** Whether an update still has something to do. */
export function isUpdating({ update }: AgentStanding): boolean {
  return update !== null && update.state !== "failed";
}

/** The ones that a click updates. */
export function readyToUpdate(agents: AgentStanding[]): AgentStanding[] {
  return agents.filter((own) => own.updatesHere && situationOf(own) === "outdated");
}

/** Takes the name of the build out, when the numbers are enough to tell the two apart. */
export function versionsToShow({ installed, latest }: AgentStanding): [string, string | null] {
  const short = (own: string | null) => own?.replace(/-[0-9a-f]{7,}$/, "") ?? null;
  return short(installed) === short(latest) && installed !== latest
    ? [installed ?? "", latest]
    : [short(installed) ?? "", short(latest)];
}
