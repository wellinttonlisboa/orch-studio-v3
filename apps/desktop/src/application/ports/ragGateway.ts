import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  CreateStandaloneRagProjectInput,
  CreateStandaloneRagProjectResult,
  RagConfig,
  RagSearchHit,
  RagStatus,
} from "@/domain/rag/rag";

/** Port for per-project RAG configuration and search. */
export interface RagGateway {
  readonly kind: TransportKind;
  getRagStatus(projectId: string): Promise<RagStatus>;
  updateRagConfig(projectId: string, config: RagConfig): Promise<RagConfig>;
  reindexProjectRag(projectId: string): Promise<RagStatus["status"]>;
  searchProjectRag(projectId: string, query: string, limit: number): Promise<RagSearchHit[]>;
  createStandaloneRagProject(
    input: CreateStandaloneRagProjectInput,
  ): Promise<CreateStandaloneRagProjectResult>;
}
