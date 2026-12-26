//! [`SecretStorePort`] with OS keychain primary and encrypted local fallback.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, generic_array::GenericArray};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use orch_application::shared::ports::PortError;
use orch_application::vault::ports::SecretStorePort;
use orch_domain::{SecretRef, VaultBackendKind};
use serde::{Deserialize, Serialize};

const SERVICE_NAME: &str = "orch-studio-v3";
const FALLBACK_BLOB: &str = "vault_fallback.enc";
const FALLBACK_KEY_FILE: &str = "vault_fallback.key";

/// Tries the OS keychain first, falling back to encrypted file storage when needed.
pub struct CompositeSecretStore {
    config_dir: PathBuf,
    kind: VaultBackendKind,
}

impl CompositeSecretStore {
    /// Builds the active store under `config_dir` (not under project `.orch-v3` dirs).
    pub fn bootstrap(config_dir: &Path) -> Result<Self, PortError> {
        let force_fallback = std::env::var("ORCH_VAULT_FORCE_FALLBACK").as_deref() == Ok("1");

        let kind = if force_fallback {
            VaultBackendKind::EncryptedLocalFallback
        } else if KeyringBackend::probe().is_ok() {
            VaultBackendKind::OsKeychain
        } else {
            VaultBackendKind::EncryptedLocalFallback
        };

        Ok(Self { config_dir: config_dir.to_path_buf(), kind })
    }

    fn put_blocking(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::put_blocking(reference, value),
            VaultBackendKind::EncryptedLocalFallback => {
                EncryptedFallbackBackend::open(&self.config_dir)?.put_blocking(reference, value)
            }
        }
    }

    fn get_blocking(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::get_blocking(reference),
            VaultBackendKind::EncryptedLocalFallback => {
                EncryptedFallbackBackend::open(&self.config_dir)?.get_blocking(reference)
            }
        }
    }

    fn delete_blocking(&self, reference: &SecretRef) -> Result<(), PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::delete_blocking(reference),
            VaultBackendKind::EncryptedLocalFallback => {
                EncryptedFallbackBackend::open(&self.config_dir)?.delete_blocking(reference)
            }
        }
    }
}

struct KeyringBackend;

impl KeyringBackend {
    fn probe() -> Result<(), PortError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "orch-v3-vault-probe")
            .map_err(|e| PortError::Repository(format!("keyring init: {e}")))?;
        entry
            .set_secret(b"ok")
            .map_err(|e| PortError::Repository(format!("keyring probe write: {e}")))?;
        entry
            .delete_credential()
            .map_err(|e| PortError::Repository(format!("keyring probe delete: {e}")))?;
        Ok(())
    }

    fn entry(reference: &SecretRef) -> Result<keyring::Entry, PortError> {
        keyring::Entry::new(SERVICE_NAME, &reference.canonical())
            .map_err(|e| PortError::Repository(format!("keyring entry: {e}")))
    }

    fn put_blocking(reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        let entry = Self::entry(reference)?;
        entry.set_secret(value).map_err(|e| PortError::Repository(format!("keyring set: {e}")))?;
        Ok(())
    }

    fn get_blocking(reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        let entry = Self::entry(reference)?;
        match entry.get_secret() {
            Ok(bytes) => Ok(Some(bytes)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(PortError::Repository(format!("keyring get: {e}"))),
        }
    }

    fn delete_blocking(reference: &SecretRef) -> Result<(), PortError> {
        let entry = Self::entry(reference)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(PortError::Repository(format!("keyring delete: {e}"))),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct FallbackPayload {
    secrets: HashMap<String, String>,
}

struct EncryptedFallbackBackend {
    blob_path: PathBuf,
    key_path: PathBuf,
}

impl EncryptedFallbackBackend {
    fn open(config_dir: &Path) -> Result<Self, PortError> {
        std::fs::create_dir_all(config_dir)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", config_dir.display())))?;
        Ok(Self {
            blob_path: config_dir.join(FALLBACK_BLOB),
            key_path: config_dir.join(FALLBACK_KEY_FILE),
        })
    }

    fn load_key(&self) -> Result<[u8; 32], PortError> {
        if self.key_path.exists() {
            let bytes = std::fs::read(&self.key_path)
                .map_err(|e| PortError::Repository(format!("read vault key: {e}")))?;
            if bytes.len() != 32 {
                return Err(PortError::Repository("invalid vault fallback key length".into()));
            }
            let mut key = [0_u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(key);
        }
        let key = ChaCha20Poly1305::generate_key(OsRng);
        let key_bytes: [u8; 32] = key.into();
        std::fs::write(&self.key_path, key_bytes)
            .map_err(|e| PortError::Repository(format!("write vault key: {e}")))?;
        Ok(key_bytes)
    }

    fn read_payload(&self) -> Result<FallbackPayload, PortError> {
        if !self.blob_path.exists() {
            return Ok(FallbackPayload::default());
        }
        let bytes = std::fs::read(&self.blob_path)
            .map_err(|e| PortError::Repository(format!("read vault blob: {e}")))?;
        if bytes.len() < 12 {
            return Err(PortError::Repository("vault blob too short".into()));
        }
        let (nonce_bytes, ciphertext) = bytes.split_at(12);
        let key = self.load_key()?;
        let cipher = ChaCha20Poly1305::new(GenericArray::from_slice(&key));
        let nonce = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| PortError::Repository(format!("decrypt vault blob: {e}")))?;
        serde_json::from_slice(&plaintext)
            .map_err(|e| PortError::Repository(format!("decode vault blob: {e}")))
    }

    fn write_payload(&self, payload: &FallbackPayload) -> Result<(), PortError> {
        let plaintext = serde_json::to_vec(payload)
            .map_err(|e| PortError::Repository(format!("encode vault blob: {e}")))?;
        let key = self.load_key()?;
        let cipher = ChaCha20Poly1305::new(GenericArray::from_slice(&key));
        let nonce = ChaCha20Poly1305::generate_nonce(OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_ref())
            .map_err(|e| PortError::Repository(format!("encrypt vault blob: {e}")))?;
        let mut bytes = nonce.to_vec();
        bytes.extend(ciphertext);
        std::fs::write(&self.blob_path, bytes)
            .map_err(|e| PortError::Repository(format!("write vault blob: {e}")))?;
        Ok(())
    }

    fn put_blocking(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        let mut payload = self.read_payload()?;
        payload.secrets.insert(reference.canonical(), encode_secret_bytes(value));
        self.write_payload(&payload)
    }

    fn get_blocking(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        let payload = self.read_payload()?;
        payload
            .secrets
            .get(&reference.canonical())
            .map_or(Ok(None), |encoded| decode_secret_bytes(encoded).map(Some))
    }

    fn delete_blocking(&self, reference: &SecretRef) -> Result<(), PortError> {
        let mut payload = self.read_payload()?;
        if payload.secrets.remove(&reference.canonical()).is_some() {
            self.write_payload(&payload)?;
        }
        Ok(())
    }
}

fn encode_secret_bytes(value: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(value.len() * 2);
    for byte in value {
        write!(out, "{byte:02x}").expect("hex append");
    }
    out
}

fn decode_secret_bytes(encoded: &str) -> Result<Vec<u8>, PortError> {
    if !encoded.len().is_multiple_of(2) {
        return Err(PortError::Repository("invalid secret encoding".into()));
    }
    let mut bytes = Vec::with_capacity(encoded.len() / 2);
    let chars: Vec<char> = encoded.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let pair: String = chars[index..index + 2].iter().collect();
        let byte = u8::from_str_radix(&pair, 16)
            .map_err(|e| PortError::Repository(format!("decode secret bytes: {e}")))?;
        bytes.push(byte);
        index += 2;
    }
    Ok(bytes)
}

#[async_trait]
impl SecretStorePort for CompositeSecretStore {
    async fn put(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        let this = self.config_dir.clone();
        let kind = self.kind;
        let reference = reference.clone();
        let bytes = value.to_vec();
        tokio::task::spawn_blocking(move || {
            let store = Self { config_dir: this, kind };
            store.put_blocking(&reference, &bytes)
        })
        .await
        .map_err(|e| PortError::Repository(format!("join vault put: {e}")))?
    }

    async fn get(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        let this = self.config_dir.clone();
        let kind = self.kind;
        let reference = reference.clone();
        tokio::task::spawn_blocking(move || {
            let store = Self { config_dir: this, kind };
            store.get_blocking(&reference)
        })
        .await
        .map_err(|e| PortError::Repository(format!("join vault get: {e}")))?
    }

    async fn delete(&self, reference: &SecretRef) -> Result<(), PortError> {
        let this = self.config_dir.clone();
        let kind = self.kind;
        let reference = reference.clone();
        tokio::task::spawn_blocking(move || {
            let store = Self { config_dir: this, kind };
            store.delete_blocking(&reference)
        })
        .await
        .map_err(|e| PortError::Repository(format!("join vault delete: {e}")))?
    }

    fn backend_kind(&self) -> VaultBackendKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orch_domain::{SecretKey, SecretScope};
    use tempfile::TempDir;

    #[tokio::test]
    async fn fallback_round_trip_secret() {
        let dir = TempDir::new().expect("temp");
        // SAFETY: test-only env mutation on a dedicated temp config dir.
        unsafe { std::env::set_var("ORCH_VAULT_FORCE_FALLBACK", "1") };
        let store = CompositeSecretStore::bootstrap(dir.path()).expect("bootstrap");
        assert_eq!(store.backend_kind(), VaultBackendKind::EncryptedLocalFallback);
        let reference =
            SecretRef::new(SecretScope::Global, SecretKey::new("TEST_KEY").expect("key"));
        store.put(&reference, b"value").await.expect("put");
        let loaded = store.get(&reference).await.expect("get").expect("some");
        assert_eq!(loaded, b"value");
        store.delete(&reference).await.expect("delete");
        assert!(store.get(&reference).await.expect("get").is_none());
        unsafe { std::env::remove_var("ORCH_VAULT_FORCE_FALLBACK") };
    }
}
