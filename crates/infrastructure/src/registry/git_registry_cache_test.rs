//! Local bare repositories as registries.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use application::registry::ports::{RegistryCache, RegistryItemSource};
use domain::{ItemKind, Registry, RegistryId, RegistryLayer, RegistryRef, RegistryUrl};
use tempfile::TempDir;

use super::{FsRegistryItemSource, GitRegistryCache};

fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "Registry Test")
        .env("GIT_AUTHOR_EMAIL", "registry@test")
        .env("GIT_COMMITTER_NAME", "Registry Test")
        .env("GIT_COMMITTER_EMAIL", "registry@test")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

fn seed_registry(work: &Path) {
    git(work, &["init", "-b", "main"]);
    std::fs::write(work.join("registry.toml"), "name = \"Org registry\"\nversion = \"1.0.0\"\n")
        .expect("manifest");
    let skill = work.join("skills").join("architecture-ddd");
    std::fs::create_dir_all(&skill).expect("skill dir");
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nslug: architecture-ddd\nversion: 1.0.0\ndescription: Keep domain logic independent\n---\nBody\n",
    )
    .expect("skill");
    let hook = work.join("hooks").join("verify-before-review");
    std::fs::create_dir_all(&hook).expect("hook dir");
    std::fs::write(
        hook.join("HOOK.md"),
        "---\nslug: verify-before-review\nversion: 1.2.0\ndescription: Verify\ncommand: ./scripts/verify.sh --fast\n---\n",
    )
    .expect("hook");
    git(work, &["add", "."]);
    git(work, &["commit", "-m", "seed"]);
    git(work, &["tag", "v1.0.0"]);
}

#[tokio::test]
async fn clones_a_bare_registry_and_reads_items() {
    let tmp = TempDir::new().expect("tmp");
    let work = tmp.path().join("work");
    std::fs::create_dir_all(&work).expect("work");
    seed_registry(&work);
    let bare = tmp.path().join("org.git");
    git(
        tmp.path(),
        &["clone", "--bare", work.to_str().expect("work"), bare.to_str().expect("bare")],
    );

    let cache_dir = tmp.path().join("cfg");
    std::fs::create_dir_all(&cache_dir).expect("cfg");
    let cache = Arc::new(GitRegistryCache::new(&cache_dir));
    let registry = Registry::new(
        RegistryId::new("org-test").expect("id"),
        "Org",
        RegistryUrl::new(bare.to_str().expect("url")).expect("url"),
        RegistryRef::new("v1.0.0").expect("ref"),
        RegistryLayer::Organization,
    )
    .expect("registry");

    let commit = cache.fetch(&registry).await.expect("fetch");
    cache.checkout(&registry, &commit).await.expect("checkout");
    let source = FsRegistryItemSource::new(cache.clone());
    let items = source.items_at(&registry, &commit).await.expect("items");
    assert!(
        items.iter().any(
            |item| item.kind() == ItemKind::Skill && item.slug().as_str() == "architecture-ddd"
        )
    );
    let hook = items.iter().find(|item| item.kind() == ItemKind::Hook).expect("hook");
    assert!(hook.is_executable());
    assert_eq!(
        source.manifest_name(&registry, &commit).await.expect("name").as_deref(),
        Some("Org registry")
    );
}

#[tokio::test]
async fn fetch_sees_a_new_commit_on_the_branch() {
    let tmp = TempDir::new().expect("tmp");
    let work = tmp.path().join("work");
    std::fs::create_dir_all(&work).expect("work");
    seed_registry(&work);
    let bare = tmp.path().join("org.git");
    git(
        tmp.path(),
        &["clone", "--bare", work.to_str().expect("work"), bare.to_str().expect("bare")],
    );

    let cache_dir = tmp.path().join("cfg");
    std::fs::create_dir_all(&cache_dir).expect("cfg");
    let cache = GitRegistryCache::new(&cache_dir);
    let registry = Registry::new(
        RegistryId::new("org-branch").expect("id"),
        "Org",
        RegistryUrl::new(bare.to_str().expect("url")).expect("url"),
        RegistryRef::new("main").expect("ref"),
        RegistryLayer::Organization,
    )
    .expect("registry");
    let first = cache.fetch(&registry).await.expect("fetch");

    let skill = work.join("skills").join("architecture-ddd").join("SKILL.md");
    std::fs::write(
        &skill,
        "---\nslug: architecture-ddd\nversion: 1.1.0\ndescription: Keep domain logic independent\n---\nBody 2\n",
    )
    .expect("skill");
    git(&work, &["add", "."]);
    git(&work, &["commit", "-m", "bump"]);
    git(&work, &["push", bare.to_str().expect("bare"), "main"]);

    let second = cache.fetch(&registry).await.expect("fetch again");
    assert_ne!(first.as_str(), second.as_str());
    let incoming = cache
        .incoming_commits(&registry, Some(&first), &second, RegistryLayer::Organization)
        .await
        .expect("log");
    assert!(!incoming.is_empty());
}

#[tokio::test]
async fn fetch_follows_a_moved_tag() {
    let tmp = TempDir::new().expect("tmp");
    let work = tmp.path().join("work");
    std::fs::create_dir_all(&work).expect("work");
    seed_registry(&work);
    let bare = tmp.path().join("org.git");
    git(
        tmp.path(),
        &["clone", "--bare", work.to_str().expect("work"), bare.to_str().expect("bare")],
    );

    let cache_dir = tmp.path().join("cfg");
    std::fs::create_dir_all(&cache_dir).expect("cfg");
    let cache = GitRegistryCache::new(&cache_dir);
    let registry = Registry::new(
        RegistryId::new("org-tag").expect("id"),
        "Org",
        RegistryUrl::new(bare.to_str().expect("url")).expect("url"),
        RegistryRef::new("v1.0.0").expect("ref"),
        RegistryLayer::Organization,
    )
    .expect("registry");
    let first = cache.fetch(&registry).await.expect("fetch");

    let skill = work.join("skills").join("architecture-ddd").join("SKILL.md");
    std::fs::write(
        &skill,
        "---\nslug: architecture-ddd\nversion: 1.1.0\ndescription: Keep domain logic independent\n---\nBody 2\n",
    )
    .expect("skill");
    git(&work, &["add", "."]);
    git(&work, &["commit", "-m", "bump"]);
    git(&work, &["tag", "-f", "v1.0.0"]);
    git(&work, &["push", "--force", bare.to_str().expect("bare"), "main", "--tags"]);

    let second = cache.fetch(&registry).await.expect("fetch moved tag");
    assert_ne!(first.as_str(), second.as_str());
}
