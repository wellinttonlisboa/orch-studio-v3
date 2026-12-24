import type { Project } from "@/domain/project/project";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";

/** Outcome of cloning a GitHub repository. */
export interface ProjectCloneResult {
  project: Project;
  initResult?: ProjectInitResult;
}
