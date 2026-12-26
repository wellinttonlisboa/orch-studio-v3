import type { TransportKind } from "@/application/ports/systemGateway";
import type { VaultGateway } from "@/application/ports/vaultGateway";
import type { VaultDeleteSecretInput, VaultSecretUpsertInput } from "@/domain/vault/vaultSecret";
import type { SecretMetadataDto, VaultStatusDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapVaultSecretMetadata,
  mapVaultSecretUpsertResult,
  mapVaultStatus,
  toUpsertVaultSecretBody,
  vaultSecretsQuery,
} from "@/infrastructure/transport/mappers/vaultMapper";

function vaultDeletePath(input: VaultDeleteSecretInput, baseUrl: string): string {
  const scope = encodeURIComponent(input.scope);
  const key = encodeURIComponent(input.key);
  let path = `/api/vault/secrets/${scope}/${key}`;
  if (input.scope === "project" && input.projectId) {
    path += `?project_id=${encodeURIComponent(input.projectId)}`;
  }
  return apiUrl(path, baseUrl);
}

export function createHttpVaultGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): VaultGateway {
  return {
    kind,
    async listSecrets(scope, projectId) {
      const query = vaultSecretsQuery(scope, projectId);
      const dtos = await getJson<SecretMetadataDto[]>(
        apiUrl(`/api/vault/secrets?${query}`, baseUrl),
      );
      return dtos.map(mapVaultSecretMetadata);
    },
    async upsertSecret(input: VaultSecretUpsertInput) {
      const dto = await putJson<SecretMetadataDto>(
        apiUrl("/api/vault/secrets", baseUrl),
        toUpsertVaultSecretBody(input),
      );
      return mapVaultSecretUpsertResult(dto);
    },
    async deleteSecret(input: VaultDeleteSecretInput) {
      await deleteJson(vaultDeletePath(input, baseUrl));
    },
    async getStatus() {
      const dto = await getJson<VaultStatusDto>(apiUrl("/api/vault/status", baseUrl));
      return mapVaultStatus(dto);
    },
  };
}
