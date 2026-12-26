//! Generates specta type registration lines for [`crate::specta_export`].

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let out_dir = env::var_os("OUT_DIR").expect("OUT_DIR");
    let regs = generate_type_regs();
    let dest = Path::new(&out_dir).join("orch_specta_type_regs.rs");
    fs::write(dest, regs).expect("write orch_specta_type_regs.rs");
}

fn generate_type_regs() -> String {
    let src_root = Path::new("src");
    let exported = collect_pub_use_names(src_root);
    let typed: Vec<String> = exported
        .into_iter()
        .filter(|name| !name.ends_with("Parts"))
        .filter(|name| type_has_specta_export(name, src_root))
        .collect();
    let regs = typed
        .iter()
        .map(|name| format!("        $types.register_mut::<{name}>();"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "macro_rules! orch_specta_type_regs {{
    ($types:ident) => {{
{regs}
    }};
}}"
    )
}

fn type_has_specta_export(name: &str, src_root: &Path) -> bool {
    for path in walk_rs_files(src_root) {
        let text = fs::read_to_string(&path).expect("read rs file");
        let Some(idx) = text
            .find(&format!("pub struct {name}"))
            .or_else(|| text.find(&format!("pub enum {name}")))
        else {
            continue;
        };
        let immediate: String = text[..idx]
            .lines()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        if immediate.contains("#[derive") && immediate.contains("Type") {
            return true;
        }
    }
    false
}

fn walk_rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                paths.extend(walk_rs_files(&path));
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                paths.push(path);
            }
        }
    }
    paths
}

fn collect_pub_use_names(src_root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for mod_path in walk_mod_rs(src_root) {
        let text = fs::read_to_string(&mod_path).expect("read mod.rs");
        collect_pub_use_blocks(&text, &mut names);
    }
    names.sort();
    names.dedup();
    names
}

fn collect_pub_use_blocks(text: &str, out: &mut Vec<String>) {
    let bytes = text.as_bytes();
    let mut index = 0;
    while let Some(rel) = text[index..].find("pub use ") {
        let start = index + rel;
        let rest = &text[start..];
        let semi_end = rest.find(';').unwrap_or(rest.len());
        if let Some(colon) = rest[..semi_end].find("::{") {
            let mut cursor = start + colon + 3;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            let mut end = cursor;
            while end < bytes.len() && bytes[end] != b'}' {
                end += 1;
            }
            if end < bytes.len() {
                let inner = &text[cursor..end];
                for part in inner.split(',') {
                    let trimmed = part.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let name = trimmed.rsplit("::").next().unwrap_or(trimmed).trim();
                    if !name.is_empty() {
                        out.push(name.to_owned());
                    }
                }
            }
            index = end.saturating_add(1);
        } else {
            let line = &rest[..semi_end];
            if let Some(name) = line.rsplit("::").next() {
                let name = name.trim();
                if !name.is_empty() && !name.contains('{') {
                    out.push(name.to_owned());
                }
            }
            index = start + semi_end + 1;
        }
    }
}

fn walk_mod_rs(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if dir.join("mod.rs").is_file() {
        paths.push(dir.join("mod.rs"));
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                paths.extend(walk_mod_rs(&path));
            }
        }
    }
    paths
}
