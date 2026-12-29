import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectFileEntry } from "@/domain/projectFiles/projectFileEntry";
import type { ProjectFilePreview } from "@/domain/projectFiles/projectFilePreview";

export type ListProjectFilesOptions = {
  rootRelative?: string;
  search?: string;
};

/** Port for browsing project worktree files. */
export interface ProjectFilesGateway {
  readonly kind: TransportKind;
  listProjectFiles(
    projectId: string,
    options?: ListProjectFilesOptions,
  ): Promise<ProjectFileEntry[]>;
  /**
   * Files and folders anywhere in the project, the closest to the words first. With a conversation,
   * the ones where it works.
   */
  findProjectFiles(
    projectId: string,
    words: string,
    sessionId?: string,
  ): Promise<ProjectFileEntry[]>;
  /** The names, among these, of files that may have a credential inside. */
  namesWithSecrets(names: string[]): Promise<string[]>;
  readProjectFile(projectId: string, relativePath: string): Promise<ProjectFilePreview>;
}
