//! [`FsRegistryItemSource`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::registry::ports::{RegistryCache, RegistryItemSource};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CommitSha, ItemKind, ItemOrigin, ItemSlug, ItemVersion, Registry, RegistryItem};

use super::content_digest::content_digest;
use super::parse_frontmatter::parse_frontmatter;
use super::parse_registry_manifest::parse_registry_manifest;

/// Reads items from a checked-out clone.
pub struct FsRegistryItemSource {
    cache: Arc<dyn RegistryCache>,
}

impl FsRegistryItemSource {
    /// Source that reads clones of `cache`.
    #[must_use]
    pub const fn new(cache: Arc<dyn RegistryCache>) -> Self {
        Self { cache }
    }
}

async fn read_item(
    path: &Path,
    kind: ItemKind,
    fallback_slug: &str,
    origin: ItemOrigin,
) -> Result<Option<RegistryItem>, PortError> {
    let text = match tokio::fs::read_to_string(path).await {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(PortError::Io(format!("read item: {error}"))),
    };
    let parsed = parse_frontmatter(&text);
    let slug = ItemSlug::new(parsed.slug.unwrap_or_else(|| fallback_slug.to_owned()))
        .map_err(PortError::rejected)?;
    let version = ItemVersion::new(parsed.version.unwrap_or_else(|| "0.0.0".to_owned()))
        .map_err(PortError::rejected)?;
    let description = parsed.description.unwrap_or_default();
    let mut item = RegistryItem::new(kind, slug, version, description, parsed.body, origin);
    if kind == ItemKind::Hook || parsed.command.is_some() {
        let command = parsed.command.unwrap_or_else(|| item.body().trim().to_owned());
        if !command.is_empty() {
            let hash = content_digest(&command);
            item = item.with_executable(command, hash);
        }
    }
    Ok(Some(item))
}

async fn collect_kind(
    root: &Path,
    kind: ItemKind,
    origin: ItemOrigin,
) -> Result<Vec<RegistryItem>, PortError> {
    let folder = root.join(kind.folder());
    let mut items = Vec::new();
    let Ok(mut dir) = tokio::fs::read_dir(&folder).await else {
        return Ok(items);
    };
    while let Some(entry) =
        dir.next_entry().await.map_err(|e| PortError::Io(format!("read items: {e}")))?
    {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            let candidates = [
                path.join("SKILL.md"),
                path.join("RULE.md"),
                path.join("HOOK.md"),
                path.join("WORKFLOW.md"),
                path.join("PROFILE.md"),
                path.join("item.md"),
            ];
            for candidate in candidates {
                if let Some(item) = read_item(&candidate, kind, &name, origin).await? {
                    items.push(item);
                    break;
                }
            }
        } else if std::path::Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("mdc"))
        {
            let slug = name.trim_end_matches(".mdc").trim_end_matches(".md");
            if let Some(item) = read_item(&path, kind, slug, origin).await? {
                items.push(item);
            }
        }
    }
    Ok(items)
}

#[async_trait]
impl RegistryItemSource for FsRegistryItemSource {
    async fn items_at(
        &self,
        registry: &Registry,
        commit: &CommitSha,
    ) -> Result<Vec<RegistryItem>, PortError> {
        self.cache.checkout(registry, commit).await?;
        let root = PathBuf::from(self.cache.clone_dir(registry).await?);
        let origin = ItemOrigin::Layer(registry.layer());
        let mut items = Vec::new();
        for kind in ItemKind::all() {
            items.extend(collect_kind(&root, kind, origin).await?);
        }
        Ok(items)
    }

    async fn manifest_name(
        &self,
        registry: &Registry,
        commit: &CommitSha,
    ) -> Result<Option<String>, PortError> {
        self.cache.checkout(registry, commit).await?;
        let path = PathBuf::from(self.cache.clone_dir(registry).await?).join("registry.toml");
        match tokio::fs::read_to_string(path).await {
            Ok(text) => Ok(parse_registry_manifest(&text).name),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(PortError::Io(format!("read registry.toml: {error}"))),
        }
    }
}
