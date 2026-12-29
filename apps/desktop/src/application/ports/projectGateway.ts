import type { TransportKind } from "@/application/ports/systemGateway";
import type { GitChoices, GitSettings } from "@/domain/project/gitSettings";
import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";
import type { Project } from "@/domain/project/project";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import type { ProjectCloneResult } from "@/domain/project/projectCloneResult";
import type { ProjectHubEntry } from "@/domain/project/projectHubEntry";
import type { ProjectIcon } from "@/domain/project/projectIcon";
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
  /** Prepares a folder as the settings of new projects say. */
  initializeProject(path: string, displayName?: string): Promise<ProjectInitResult>;
  getNewProjectDefaults(): Promise<NewProjectDefaults>;
  saveNewProjectDefaults(defaults: NewProjectDefaults): Promise<NewProjectDefaults>;
  activateProject(id: string): Promise<Project>;
  /** Changes how it shows on this computer. Without an icon, one is made from the name. */
  customizeProject(id: string, displayName: string, icon: ProjectIcon | null): Promise<Project>;
  /** Tells where its folder is now. */
  moveProject(id: string, path: string): Promise<Project>;
  /** Opens its `.code/project.toml` in the editor of this computer. */
  openProjectConfig(path: string): Promise<void>;
  /** Puts it away without losing anything, or brings it back. */
  archiveProject(id: string, archived: boolean): Promise<Project>;
  toggleProjectFavorite(id: string, favorite?: boolean): Promise<Project>;
  /** Git of a project or, with null, of every project. */
  getGitSettings(projectId: string | null): Promise<GitSettings>;
  saveGitSettings(projectId: string | null, choices: GitChoices): Promise<GitSettings>;
  /** Lets a command that came with the repository run on this computer. */
  trustCommand(projectId: string, command: string): Promise<void>;
  cloneGitHubProject(input: {
    repo: string;
    /** Folder that gets the one of the repository. */
    parentDir: string;
    displayName?: string;
  }): Promise<ProjectCloneResult>;
}
