import type { TransportKind } from "@/application/ports/systemGateway";
import type { ProjectAction, ProjectActionDraft } from "@/domain/projectAction/projectAction";
import type { Terminal, TerminalPlace } from "@/domain/terminal/terminal";

/** Port for the actions of the projects. */
export interface ProjectActionGateway {
  readonly kind: TransportKind;
  list(projectId: string): Promise<ProjectAction[]>;
  /** Creates it, or changes the one with its id. */
  save(projectId: string, action: ProjectActionDraft): Promise<void>;
  remove(projectId: string, actionId: string): Promise<void>;
  /** Runs one, or gives the terminal where it already works. */
  run(projectId: string, actionId: string, place: TerminalPlace): Promise<Terminal>;
}
