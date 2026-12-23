import type {
  CreateStandaloneRagProjectResult,
  RagConfig,
  RagIndexStatus,
  RagSearchHit,
  RagSourceKind,
  RagStatus,
} from "@/domain/rag/rag";
import type {
  CreateStandaloneRagProjectResultDto,
  RagConfigDto,
  RagIndexStatusDto,
  RagSearchHitDto,
  RagStatusDto,
  UpdateRagConfigInputDto,
} from "@/infrastructure/generated/bindings";

function mapSourceKind(token: string): RagSourceKind {
  return token === "knowledge" ? "knowledge" : "project_file";
}

export function mapRagConfig(dto: RagConfigDto): RagConfig {
  return {
    enabled: dto.enabled,
    chunkSize: dto.chunk_size,
    chunkOverlap: dto.chunk_overlap,
    includeGlobs: dto.include_globs,
    excludeGlobs: dto.exclude_globs,
  };
}

export function mapRagIndexStatus(dto: RagIndexStatusDto): RagIndexStatus {
  return {
    enabled: dto.enabled,
    indexed: dto.indexed,
    documentCount: dto.document_count,
    chunkCount: dto.chunk_count,
    lastIndexedAtUnixMs: dto.last_indexed_at_unix_ms ?? null,
    lastError: dto.last_error ?? null,
  };
}

export function mapRagStatus(dto: RagStatusDto): RagStatus {
  return {
    config: mapRagConfig(dto.config),
    status: mapRagIndexStatus(dto.status),
  };
}

export function mapRagSearchHit(dto: RagSearchHitDto): RagSearchHit {
  return {
    sourcePath: dto.source_path,
    sourceKind: mapSourceKind(dto.source_kind),
    snippet: dto.snippet,
    score: dto.score ?? 0,
    chunkIndex: dto.chunk_index,
  };
}

export function toUpdateRagConfigInput(config: RagConfig): UpdateRagConfigInputDto {
  return {
    enabled: config.enabled,
    chunk_size: config.chunkSize,
    chunk_overlap: config.chunkOverlap,
    include_globs: config.includeGlobs,
    exclude_globs: config.excludeGlobs,
  };
}

export function mapStandaloneRagResult(
  dto: CreateStandaloneRagProjectResultDto,
): CreateStandaloneRagProjectResult {
  return {
    projectId: dto.project.id,
    displayName: dto.project.display_name,
    path: dto.project.path,
    ragConfig: mapRagConfig(dto.rag_config),
  };
}
