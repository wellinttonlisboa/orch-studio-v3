import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  VaultDeleteSecretInput,
  VaultSecretMetadata,
  VaultSecretUpsertInput,
  VaultSecretUpsertResult,
} from "@/domain/vault/vaultSecret";
import type { VaultStatus } from "@/domain/vault/vaultStatus";

/** Port for native OS vault secret metadata and writes. */
export interface VaultGateway {
  readonly kind: TransportKind;
  listSecrets(
    scope: "global" | "project",
    projectId: string | null,
  ): Promise<VaultSecretMetadata[]>;
  upsertSecret(input: VaultSecretUpsertInput): Promise<VaultSecretUpsertResult>;
  deleteSecret(input: VaultDeleteSecretInput): Promise<void>;
  getStatus(): Promise<VaultStatus>;
}
