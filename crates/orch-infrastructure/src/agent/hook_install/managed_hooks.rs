//! Orch-tagged hook JSON merge helpers.

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::{InstalledHookAction, InstalledHookFile};
use serde_json::{Value, json};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

pub const ORCH_HOOK_TAG: &str = "orch-studio-v3:hooks";

pub fn orch_hook_entry(orch_cli_command: &str) -> Value {
    json!({
        "matcher": "*",
        "hooks": [{
            "type": "command",
            "command": orch_cli_command,
            "tag": ORCH_HOOK_TAG
        }]
    })
}

pub fn merge_settings_hooks(
    project_root: &Path,
    relative_path: &str,
    orch_cli_command: &str,
) -> Result<InstalledHookFile, PortError> {
    let path = resolve_safe_relative_path(project_root, relative_path)?;
    let mut root: Value = read_json_object(&path, relative_path)?;
    let hooks_key = "hooks";
    let mut hooks = root.get(hooks_key).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    hooks.retain(|entry| !is_orch_hook_entry(entry));
    hooks.push(orch_hook_entry(orch_cli_command));
    if let Some(obj) = root.as_object_mut() {
        obj.insert(hooks_key.to_owned(), Value::Array(hooks));
    }
    write_json_pretty(&path, &root)?;
    Ok(InstalledHookFile::new(relative_path.to_owned(), InstalledHookAction::Installed))
}

pub fn remove_settings_hooks(
    project_root: &Path,
    relative_path: &str,
) -> Result<InstalledHookFile, PortError> {
    let path = resolve_safe_relative_path(project_root, relative_path)?;
    if !path.is_file() {
        return Ok(InstalledHookFile::new(
            relative_path.to_owned(),
            InstalledHookAction::Unchanged,
        ));
    }
    let mut root = read_json_object(&path, relative_path)?;
    let Some(hooks) = root.get_mut("hooks").and_then(|v| v.as_array_mut()) else {
        return Ok(InstalledHookFile::new(
            relative_path.to_owned(),
            InstalledHookAction::Unchanged,
        ));
    };
    let before = hooks.len();
    hooks.retain(|entry| !is_orch_hook_entry(entry));
    if hooks.len() == before {
        return Ok(InstalledHookFile::new(
            relative_path.to_owned(),
            InstalledHookAction::Unchanged,
        ));
    }
    write_json_pretty(&path, &root)?;
    Ok(InstalledHookFile::new(relative_path.to_owned(), InstalledHookAction::Removed))
}

pub fn settings_has_orch_hooks(
    project_root: &Path,
    relative_path: &str,
) -> Result<bool, PortError> {
    let path = resolve_safe_relative_path(project_root, relative_path)?;
    if !path.is_file() {
        return Ok(false);
    }
    let root = read_json_object(&path, relative_path)?;
    Ok(root
        .get("hooks")
        .and_then(|v| v.as_array())
        .is_some_and(|arr| arr.iter().any(is_orch_hook_entry)))
}

fn read_json_object(path: &Path, relative_path: &str) -> Result<Value, PortError> {
    if !path.is_file() {
        return Ok(json!({}));
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
    let root: Value = serde_json::from_str(&text)
        .map_err(|_| PortError::Validation(format!("refusing malformed JSON: {relative_path}")))?;
    if !root.is_object() {
        return Err(PortError::Validation(format!("refusing non-object JSON: {relative_path}")));
    }
    Ok(root)
}

fn write_json_pretty(path: &Path, value: &Value) -> Result<(), PortError> {
    create_parent_dirs(path)?;
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|e| PortError::Io(format!("encode {}: {e}", path.display())))?;
    std::fs::write(path, bytes).map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))
}

fn is_orch_hook_entry(entry: &Value) -> bool {
    if entry.get("tag").and_then(|t| t.as_str()) == Some(ORCH_HOOK_TAG) {
        return true;
    }
    entry.get("hooks").and_then(|v| v.as_array()).is_some_and(|hooks| {
        hooks.iter().any(|h| h.get("tag").and_then(|t| t.as_str()) == Some(ORCH_HOOK_TAG))
    })
}
