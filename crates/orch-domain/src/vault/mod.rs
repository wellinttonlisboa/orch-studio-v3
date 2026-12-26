//! Native OS vault metadata model (values stay behind outbound ports).

mod error;
mod secret_key;
mod secret_metadata;
mod secret_ref;
mod secret_scope;
mod vault_backend_kind;

pub use error::SecretVaultError;
pub use secret_key::SecretKey;
pub use secret_metadata::SecretMetadata;
pub use secret_ref::SecretRef;
pub use secret_scope::SecretScope;
pub use vault_backend_kind::VaultBackendKind;
