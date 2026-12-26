/** Vault metadata row (never includes the raw secret value). */
export interface VaultSecretMetadata {
  scopeToken: string;
  projectId: string | null;
  key: string;
  label: string;
  description: string | null;
  allowedAgentProfileSlugs: string[];
  reference: string;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
}

export interface VaultSecretUpsertInput {
  scope: "global" | "project";
  projectId: string | null;
  key: string;
  label: string;
  description: string | null;
  allowedAgentProfileSlugs: string[];
  /** Plain-text secret value — required on create; omit on metadata-only updates. */
  value?: string;
}

export interface VaultSecretUpsertResult {
  metadata: VaultSecretMetadata;
  reference: string;
}

export interface VaultDeleteSecretInput {
  scope: "global" | "project";
  projectId: string | null;
  key: string;
}
