export type McpTransport = {
  kind: "stdio" | "http";
  command: string | null;
  args: string[];
  env: string[];
  url: string | null;
  headers: string[];
};

export type McpServer = {
  id: string;
  displayName: string;
  scopeKind: "global" | "project";
  projectId: string | null;
  enabled: boolean;
  transport: McpTransport;
};

export type McpServerInput = {
  id: string;
  displayName: string;
  enabled: boolean;
  transport: McpTransport;
};

export type McpToolSummary = {
  name: string;
  description: string;
};

export type McpProbeResult = {
  ok: boolean;
  serverName: string | null;
  serverVersion: string | null;
  tools: McpToolSummary[];
  errorMessage: string | null;
  latencyMs: number | null;
};

export type McpRagExposure = {
  exposeRagSearch: boolean;
  exposeRagStatus: boolean;
  exposeKnowledgeList: boolean;
};
