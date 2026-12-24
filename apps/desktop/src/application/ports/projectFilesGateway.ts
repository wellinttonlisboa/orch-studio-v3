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
  readProjectFile(projectId: string, relativePath: string): Promise<ProjectFilePreview>;
}
