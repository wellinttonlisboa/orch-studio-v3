export type VaultBackendKind = "os_keychain" | "encrypted_local_fallback";

export interface VaultStatus {
  backend: VaultBackendKind;
}
