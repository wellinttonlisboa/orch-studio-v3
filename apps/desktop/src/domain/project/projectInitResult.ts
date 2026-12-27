import type { Project } from "@/domain/project/project";

/** Outcome of initializing Code Studio workspace files and registering the project. */
export interface ProjectInitResult {
  project: Project;
  createdFiles: string[];
  skippedFiles: string[];
  gitInitialized: boolean;
}
