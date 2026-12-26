import type {
  VaultDeleteSecretInput,
  VaultSecretMetadata,
  VaultSecretUpsertInput,
  VaultSecretUpsertResult,
} from "@/domain/vault/vaultSecret";
import type { VaultBackendKind, VaultStatus } from "@/domain/vault/vaultStatus";
import type {
  UpsertSecretBody,
  VaultSecretMetadataDto,
  VaultStatusDto,
} from "@/infrastructure/generated/bindings";

function parseScopeToken(scopeToken: string): {
  scope: "global" | "project";
  projectId: string | null;
} {
  if (scopeToken === "global") {
    return { scope: "global", projectId: null };
  }
  if (scopeToken.startsWith("project:")) {
    return { scope: "project", projectId: scopeToken.slice("project:".length) };
  }
  return { scope: "global", projectId: null };
}

export function mapVaultSecretMetadata(dto: VaultSecretMetadataDto): VaultSecretMetadata {
  const parsed = parseScopeToken(dto.scope_token);
  return {
    scopeToken: dto.scope_token,
    projectId: parsed.projectId,
    key: dto.key,
    label: dto.label,
    description: dto.description ?? null,
    allowedAgentProfileSlugs: dto.allowed_agent_profile_slugs,
    reference: dto.reference,
    createdAtUnixMs: dto.created_at_unix_ms ?? 0,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
  };
}

export function toUpsertVaultSecretBody(input: VaultSecretUpsertInput): UpsertSecretBody {
  const body: UpsertSecretBody = {
    scope: input.scope,
    project_id: input.projectId,
    key: input.key,
    label: input.label,
    description: input.description,
    allowed_agent_profile_slugs: input.allowedAgentProfileSlugs,
  };
  if (input.value != null && input.value.length > 0) {
    body.value = input.value;
  }
  return body;
}

export function mapVaultSecretUpsertResult(dto: VaultSecretMetadataDto): VaultSecretUpsertResult {
  const metadata = mapVaultSecretMetadata(dto);
  return {
    metadata,
    reference: metadata.reference,
  };
}

export function vaultSecretsQuery(scope: "global" | "project", projectId: string | null): string {
  const params = new URLSearchParams();
  params.set("scope", scope);
  if (scope === "project" && projectId) {
    params.set("project_id", projectId);
  }
  return params.toString();
}

export function vaultDeleteQuery(input: VaultDeleteSecretInput): string {
  const params = new URLSearchParams();
  params.set("scope", input.scope);
  params.set("key", input.key);
  if (input.scope === "project" && input.projectId) {
    params.set("project_id", input.projectId);
  }
  return params.toString();
}

function mapBackendKind(token: string): VaultBackendKind {
  if (token === "os_keychain" || token === "encrypted_local_fallback") {
    return token;
  }
  return "encrypted_local_fallback";
}

export function mapVaultStatus(dto: VaultStatusDto): VaultStatus {
  return {
    backend: mapBackendKind(dto.backend_kind),
  };
}
