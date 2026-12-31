import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectWorkspace } from "@/domain/workspace/projectWorkspace";

/** Port for workspaces that group projects. */
export interface ProjectWorkspaceGateway {
  readonly kind: TransportKind;
  listWorkspaces(): Promise<ProjectWorkspace[]>;
  createWorkspace(input: {
    name: string;
    id?: string;
    projectIds: string[];
  }): Promise<ProjectWorkspace>;
  showWorkspace(id: string): Promise<ProjectWorkspace>;
  updateWorkspace(
    id: string,
    input: { name?: string; projectIds: string[] },
  ): Promise<ProjectWorkspace>;
}
