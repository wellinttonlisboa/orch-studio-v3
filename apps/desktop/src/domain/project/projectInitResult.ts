import type { Project } from "@/domain/project/project";

/** Outcome of initializing Orch v3 workspace files and registering the project. */
export interface ProjectInitResult {
  project: Project;
  createdFiles: string[];
  skippedFiles: string[];
  gitInitialized: boolean;
}
