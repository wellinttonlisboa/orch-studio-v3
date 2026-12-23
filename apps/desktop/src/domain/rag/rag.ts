export type RagSourceKind = "knowledge" | "project_file";

export type RagConfig = {
  enabled: boolean;
  chunkSize: number;
  chunkOverlap: number;
  includeGlobs: string[];
  excludeGlobs: string[];
};

export type RagIndexStatus = {
  enabled: boolean;
  indexed: boolean;
  documentCount: number;
  chunkCount: number;
  lastIndexedAtUnixMs: number | null;
  lastError: string | null;
};

export type RagStatus = {
  config: RagConfig;
  status: RagIndexStatus;
};

export type RagSearchHit = {
  sourcePath: string;
  sourceKind: RagSourceKind;
  snippet: string;
  score: number;
  chunkIndex: number;
};

export type CreateStandaloneRagProjectInput = {
  parentPath: string;
  folderName: string;
  displayName?: string;
  initGit: boolean;
};

export type CreateStandaloneRagProjectResult = {
  projectId: string;
  displayName: string;
  path: string;
  ragConfig: RagConfig;
};
