import type { Project } from "@/domain/project/project";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import type { ProjectStanding } from "@/domain/project/projectStanding";

/** All that the page of the projects says of one of them. */
export type ProjectRow = {
  project: Project;
  entry: ProjectHubEntry;
  standing: ProjectStanding;
};

export type ProjectViewMode = "cards" | "list";
