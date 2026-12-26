import type { TransportKind } from "@/application/ports/systemGateway";
import type { VaultGateway } from "@/application/ports/vaultGateway";
import type { VaultDeleteSecretInput, VaultSecretUpsertInput } from "@/domain/vault/vaultSecret";
import type {
  VaultSecretMetadataDto,
  VaultSecretUpsertResultDto,
  VaultStatusDto,
} from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  postJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapVaultSecretMetadata,
  mapVaultSecretUpsertResult,
  mapVaultStatus,
  toUpsertVaultSecretBody,
  vaultDeleteQuery,
  vaultSecretsQuery,
} from "@/infrastructure/transport/mappers/vaultMapper";

export function createHttpVaultGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): VaultGateway {
  return {
    kind,
    async listSecrets(scope, projectId) {
      const query = vaultSecretsQuery(scope, projectId);
      const dtos = await getJson<VaultSecretMetadataDto[]>(
        apiUrl(`/api/v3/vault/secrets?${query}`, baseUrl),
      );
      return dtos.map(mapVaultSecretMetadata);
    },
    async upsertSecret(input: VaultSecretUpsertInput) {
      const dto = await postJson<VaultSecretUpsertResultDto>(
        apiUrl("/api/v3/vault/secrets", baseUrl),
        toUpsertVaultSecretBody(input),
      );
      return mapVaultSecretUpsertResult(dto);
    },
    async deleteSecret(input: VaultDeleteSecretInput) {
      const query = vaultDeleteQuery(input);
      await deleteJson(apiUrl(`/api/v3/vault/secrets?${query}`, baseUrl));
    },
    async getStatus() {
      const dto = await getJson<VaultStatusDto>(apiUrl("/api/v3/vault/status", baseUrl));
      return mapVaultStatus(dto);
    },
  };
}
