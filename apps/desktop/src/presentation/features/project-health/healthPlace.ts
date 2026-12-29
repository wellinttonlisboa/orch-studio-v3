import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";

/** A project whose health shows. */
export type HealthPlace = {
  id: string;
  path: string;
  /** The folder as people read it. */
  shortPath: string;
  /** Branches to begin the work from. */
  branches: string[];
};

export function placeOf({ id, path, shortPath, git }: ProjectHubEntry): HealthPlace {
  return { id, path, shortPath, branches: [...git.localBranches, ...git.remoteBranches] };
}
