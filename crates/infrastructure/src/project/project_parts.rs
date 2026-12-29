//! [`project_parts`].

use std::path::{Path, PathBuf};

/// How far under the root a part of a project is looked for, as `apps/web`.
const DEEPEST: usize = 2;
/// A project with more folders than this is told by the first ones.
const MOST: usize = 80;
/// What other people wrote, or what a build made.
const NOT_PARTS: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    "vendor",
    "venv",
    "coverage",
    "tests",
    "test",
    "e2e",
    "examples",
    "docs",
];

/// The folders where an app or a library of a project may be: the root first, then the nearest
/// ones.
pub fn project_parts(root: &Path) -> Vec<PathBuf> {
    let mut parts = vec![root.to_path_buf()];
    let mut level = parts.clone();
    for _ in 0..DEEPEST {
        let entries = level.iter().filter_map(|folder| std::fs::read_dir(folder).ok());
        let mut next: Vec<_> = entries
            .flatten()
            .flatten()
            .filter(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                entry.file_type().is_ok_and(|own| own.is_dir())
                    && !name.starts_with('.')
                    && !NOT_PARTS.contains(&name.as_ref())
            })
            .map(|entry| entry.path())
            .collect();
        next.sort();
        next.truncate(MOST - parts.len());
        parts.extend(next.iter().cloned());
        level = next;
    }
    parts
}
