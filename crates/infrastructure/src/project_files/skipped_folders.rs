//! Folders that nobody looks for a file in.

const SKIPPED: &[&str] = &[".git", "node_modules", "target"];

pub(super) fn is_skipped(name: &str) -> bool {
    SKIPPED.contains(&name)
}
