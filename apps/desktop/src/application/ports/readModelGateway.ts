import type { TransportKind } from "@/application/ports/systemGateway";
import type { ReadModelStatus } from "@/domain/read_model/readModelStatus";
import type { WorkspaceSearchHit } from "@/domain/read_model/workspaceSearchHit";

export type WorkspaceSearchParams = {
  query: string;
  projectId?: string | null;
  limit?: number;
};

/** Port for the SQLite workspace read model. */
export interface ReadModelGateway {
  readonly kind: TransportKind;
  getStatus(): Promise<ReadModelStatus>;
  rebuild(projectId?: string | null): Promise<ReadModelStatus>;
  searchWorkspace(params: WorkspaceSearchParams): Promise<WorkspaceSearchHit[]>;
}
