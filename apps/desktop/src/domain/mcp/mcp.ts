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

/** A typed credential; its value goes to the vault and never comes back. */
export type McpSecretInput = { entry: string; value: string };

export type McpServerInput = {
  id: string;
  displayName: string;
  enabled: boolean;
  transport: McpTransport;
  secrets: McpSecretInput[];
};

export type McpTool = {
  name: string;
  description: string;
  access: "read" | "write";
  allowed: boolean;
};

export type McpCheck = {
  /** Translatable reason, or null when the server answered. */
  failure: string | null;
  /** What the system or the server said, untranslated. */
  detail: string | null;
  tools: McpTool[];
};

export type McpServerStatus =
  "ready" | "off" | "missing_key" | "needs_sign_in" | "unchecked" | "failed";

export type McpKey = { entry: string; kept: boolean };

export type McpSession = {
  issuer: string;
  signedInAt: number;
  expiresAt: number | null;
  renews: boolean;
};

/** A server and how it stands on this machine. */
export type McpServerOverview = McpServer & {
  status: McpServerStatus;
  keys: McpKey[];
  check: McpCheck | null;
  checkedAt: number | null;
  session: McpSession | null;
};

export type McpCatalogInput = { id: string; secret: boolean; required: boolean };

export type McpCatalogEntry = {
  id: string;
  name: string;
  publisher: string;
  official: boolean;
  category: string;
  icon: string | null;
  transport: McpTransport;
  inputs: McpCatalogInput[];
  signIn: "none" | "browser" | "registered_app";
  setupUrl: string | null;
};

export type McpSignInState = "waiting" | "checking" | "done" | "cancelled" | "failed";

export type McpSignIn = {
  state: McpSignInState;
  detail: string | null;
  link: string;
  redirect: string;
};

export type McpSignInRequest = {
  clientId: string | null;
  clientSecret: string | null;
  /** Words of the page the browser ends on, in the language of the person. */
  doneTitle: string;
  doneText: string;
  failedTitle: string;
  failedText: string;
};

export type McpRagExposure = {
  exposeRagSearch: boolean;
  exposeRagStatus: boolean;
  exposeKnowledgeList: boolean;
};
