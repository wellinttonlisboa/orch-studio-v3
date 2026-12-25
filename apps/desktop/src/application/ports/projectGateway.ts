import type { TransportKind } from "@/application/ports/systemGateway";
import type { Project } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import type { ProjectGitPolicy, ProjectGitPolicyInput } from "@/domain/project/projectGitPolicy";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import type { ProjectInitResult } from "@/domain/project/projectInitResult";

/** Port for project registry and directory picking. */
export interface ProjectGateway {
  readonly kind: TransportKind;
  listProjects(): Promise<Project[]>;
  listProjectsHub(): Promise<ProjectHubEntry[]>;
  registerProject(path: string, displayName?: string): Promise<Project>;
  removeProject(id: string): Promise<void>;
  /** Native folder picker when supported; otherwise `null`. */
  pickProjectDirectory(): Promise<string | null>;
  analyzeProject(path: string): Promise<ProjectAnalysis>;
  initializeProject(
    path: string,
    options?: {
      displayName?: string;
      initGit?: boolean;
    },
  ): Promise<ProjectInitResult>;
  activateProject(id: string): Promise<Project>;
  toggleProjectFavorite(id: string, favorite?: boolean): Promise<Project>;
  updateProjectGitPolicy(
    projectId: string,
    policy: ProjectGitPolicyInput,
  ): Promise<ProjectGitPolicy>;
  cloneGitHubProject(input: {
    repo: string;
    destinationDir: string;
    displayName?: string;
    initializeOrch?: boolean;
  }): Promise<ProjectCloneResult>;
}
