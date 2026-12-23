import type { TransportKind } from "@/application/ports/systemGateway";
import type { Project } from "@/domain/project/project";

/** Port for project listing. */
export interface ProjectGateway {
  readonly kind: TransportKind;
  listProjects(): Promise<Project[]>;
}
