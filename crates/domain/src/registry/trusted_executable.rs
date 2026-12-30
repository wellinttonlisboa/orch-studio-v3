//! Whether an executable registry item may run.

use super::content_hash::ContentHash;
use super::registry_item::RegistryItem;

/// An executable item never runs until its content hash is trusted.
#[must_use]
pub fn executable_may_run(item: &RegistryItem, trusted_keys: &[String]) -> bool {
    item.content_hash().is_none_or(|hash| trusted_keys.iter().any(|key| key == &hash.trust_key()))
}

/// Trust key of a hash, as stored in TrustedCommands.
#[must_use]
pub fn trust_key_of(hash: &ContentHash) -> String {
    hash.trust_key()
}

#[cfg(test)]
mod tests {
    use super::executable_may_run;
    use crate::registry::{
        ContentHash, ItemKind, ItemOrigin, ItemSlug, ItemVersion, RegistryItem, RegistryLayer,
    };

    #[test]
    fn an_untrusted_hook_does_not_run() {
        let hash = ContentHash::new("a".repeat(64)).expect("hash");
        let item = RegistryItem::new(
            ItemKind::Hook,
            ItemSlug::new("check-pix-contract").expect("slug"),
            ItemVersion::new("1.0.0").expect("version"),
            "Pix",
            "body",
            ItemOrigin::Layer(RegistryLayer::Workspace),
        )
        .with_executable("node scripts/check-pix-contract.js", hash.clone());
        assert!(!executable_may_run(&item, &[]));
        assert!(executable_may_run(&item, &[hash.trust_key()]));
    }
}
