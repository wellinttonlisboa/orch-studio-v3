//! [`SecretStorePort`] with OS keychain primary and encrypted local fallback.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use application::shared::ports::PortError;
use application::vault::ports::SecretStorePort;
use async_trait::async_trait;
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, generic_array::GenericArray};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use domain::{SecretRef, VaultBackendKind};
use serde::{Deserialize, Serialize};

const SERVICE_NAME: &str = "code-studio";
/// Service of the keychain under the previous name of the app. A secret moves when it is read.
const PREVIOUS_SERVICE_NAME: &str = "orch-studio-v3";
const FALLBACK_BLOB: &str = "vault_fallback.enc";
const FALLBACK_KEY_FILE: &str = "vault_fallback.key";

/// Tries the OS keychain first, falling back to encrypted file storage when needed.
pub struct CompositeSecretStore {
    config_dir: PathBuf,
    kind: VaultBackendKind,
    fallback_lock: Arc<Mutex<()>>,
}

impl CompositeSecretStore {
    /// Encrypted fallback only (integration tests and isolated config dirs).
    pub fn bootstrap_encrypted_fallback(config_dir: &Path) -> Result<Self, PortError> {
        Ok(Self {
            config_dir: config_dir.to_path_buf(),
            kind: VaultBackendKind::EncryptedLocalFallback,
            fallback_lock: Arc::new(Mutex::new(())),
        })
    }

    /// Probes the OS keychain on a blocking thread, then picks the active backend.
    pub async fn bootstrap_production(config_dir: &Path) -> Result<Self, PortError> {
        let kind = tokio::task::spawn_blocking(|| {
            if KeyringBackend::probe().is_ok() {
                VaultBackendKind::OsKeychain
            } else {
                VaultBackendKind::EncryptedLocalFallback
            }
        })
        .await
        .map_err(|e| PortError::Repository(format!("join keyring probe: {e}")))?;
        Ok(Self {
            config_dir: config_dir.to_path_buf(),
            kind,
            fallback_lock: Arc::new(Mutex::new(())),
        })
    }

    fn put_blocking(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::put_blocking(reference, value),
            VaultBackendKind::EncryptedLocalFallback => {
                let _guard = self
                    .fallback_lock
                    .lock()
                    .map_err(|e| PortError::Repository(format!("vault fallback lock: {e}")))?;
                EncryptedFallbackBackend::open(&self.config_dir)?.put_blocking(reference, value)
            }
        }
    }

    fn get_blocking(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::get_blocking(reference),
            VaultBackendKind::EncryptedLocalFallback => {
                let _guard = self
                    .fallback_lock
                    .lock()
                    .map_err(|e| PortError::Repository(format!("vault fallback lock: {e}")))?;
                EncryptedFallbackBackend::open(&self.config_dir)?.get_blocking(reference)
            }
        }
    }

    fn delete_blocking(&self, reference: &SecretRef) -> Result<(), PortError> {
        match self.kind {
            VaultBackendKind::OsKeychain => KeyringBackend::delete_blocking(reference),
            VaultBackendKind::EncryptedLocalFallback => {
                let _guard = self
                    .fallback_lock
                    .lock()
                    .map_err(|e| PortError::Repository(format!("vault fallback lock: {e}")))?;
                EncryptedFallbackBackend::open(&self.config_dir)?.delete_blocking(reference)
            }
        }
    }
}

struct KeyringBackend;

impl KeyringBackend {
    fn probe() -> Result<(), PortError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "vault-probe")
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
        Self::entry_of(SERVICE_NAME, reference)
    }

    fn entry_of(service: &str, reference: &SecretRef) -> Result<keyring::Entry, PortError> {
        keyring::Entry::new(service, &reference.canonical())
            .map_err(|e| PortError::Repository(format!("keyring entry: {e}")))
    }

    fn put_blocking(reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        let entry = Self::entry(reference)?;
        entry.set_secret(value).map_err(|e| PortError::Repository(format!("keyring set: {e}")))?;
        Ok(())
    }

    fn get_blocking(reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        if let Some(value) = Self::read(SERVICE_NAME, reference)? {
            return Ok(Some(value));
        }
        let previous = Self::read(PREVIOUS_SERVICE_NAME, reference)?;
        if let Some(value) = &previous {
            Self::put_blocking(reference, value)?;
        }
        Ok(previous)
    }

    fn read(service: &str, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        match Self::entry_of(service, reference)?.get_secret() {
            Ok(bytes) => Ok(Some(bytes)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(PortError::Repository(format!("keyring get: {e}"))),
        }
    }

    /// Deletes both copies: one left under the previous name would bring the secret back.
    fn delete_blocking(reference: &SecretRef) -> Result<(), PortError> {
        for service in [SERVICE_NAME, PREVIOUS_SERVICE_NAME] {
            match Self::entry_of(service, reference)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(e) => return Err(PortError::Repository(format!("keyring delete: {e}"))),
            }
        }
        Ok(())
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
        #[cfg(unix)]
        restrict_dir_mode(config_dir, 0o700)?;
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
        #[cfg(unix)]
        restrict_file_mode(&self.key_path, 0o600)?;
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
        let tmp_path = self.blob_path.with_extension("enc.tmp");
        std::fs::write(&tmp_path, bytes)
            .map_err(|e| PortError::Repository(format!("write vault blob tmp: {e}")))?;
        #[cfg(unix)]
        restrict_file_mode(&tmp_path, 0o600)?;
        std::fs::rename(&tmp_path, &self.blob_path)
            .map_err(|e| PortError::Repository(format!("commit vault blob: {e}")))?;
        #[cfg(unix)]
        restrict_file_mode(&self.blob_path, 0o600)?;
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

#[cfg(unix)]
fn restrict_file_mode(path: &Path, mode: u32) -> Result<(), PortError> {
    use std::os::unix::fs::PermissionsExt;
    let perms = std::fs::Permissions::from_mode(mode);
    std::fs::set_permissions(path, perms)
        .map_err(|e| PortError::Repository(format!("chmod {}: {e}", path.display())))
}

#[cfg(unix)]
fn restrict_dir_mode(path: &Path, mode: u32) -> Result<(), PortError> {
    restrict_file_mode(path, mode)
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
        let this = self.clone_for_blocking();
        let reference = reference.clone();
        let bytes = value.to_vec();
        tokio::task::spawn_blocking(move || this.put_blocking(&reference, &bytes))
            .await
            .map_err(|e| PortError::Repository(format!("join vault put: {e}")))?
    }

    async fn get(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        let this = self.clone_for_blocking();
        let reference = reference.clone();
        tokio::task::spawn_blocking(move || this.get_blocking(&reference))
            .await
            .map_err(|e| PortError::Repository(format!("join vault get: {e}")))?
    }

    async fn delete(&self, reference: &SecretRef) -> Result<(), PortError> {
        let this = self.clone_for_blocking();
        let reference = reference.clone();
        tokio::task::spawn_blocking(move || this.delete_blocking(&reference))
            .await
            .map_err(|e| PortError::Repository(format!("join vault delete: {e}")))?
    }

    fn backend_kind(&self) -> VaultBackendKind {
        self.kind
    }
}

impl CompositeSecretStore {
    fn clone_for_blocking(&self) -> Self {
        Self {
            config_dir: self.config_dir.clone(),
            kind: self.kind,
            fallback_lock: Arc::clone(&self.fallback_lock),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{SecretKey, SecretScope};
    use tempfile::TempDir;

    #[tokio::test]
    async fn fallback_round_trip_secret() {
        let dir = TempDir::new().expect("temp");
        let store =
            CompositeSecretStore::bootstrap_encrypted_fallback(dir.path()).expect("bootstrap");
        assert_eq!(store.backend_kind(), VaultBackendKind::EncryptedLocalFallback);
        let reference =
            SecretRef::new(SecretScope::Global, SecretKey::new("TEST_KEY").expect("key"));
        store.put(&reference, b"value").await.expect("put");
        let loaded = store.get(&reference).await.expect("get").expect("some");
        assert_eq!(loaded, b"value");
        store.delete(&reference).await.expect("delete");
        assert!(store.get(&reference).await.expect("get").is_none());
    }
}
