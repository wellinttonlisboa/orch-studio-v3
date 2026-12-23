//! Orch-tagged hook JSON merge helpers.

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::{InstalledHookAction, InstalledHookFile};
use serde_json::{Map, Value, json};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

pub const ORCH_HOOK_TAG: &str = "orch-studio-v3:hooks";

/// Event bucket under `"hooks"` where Orch installs its guardrail command.
pub const ORCH_HOOK_EVENT: &str = "Stop";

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
    let hooks_object = ensure_hooks_object(&mut root, relative_path)?;
    let event_entries = orch_event_entries_mut(hooks_object)?;
    event_entries.retain(|entry| !is_orch_hook_entry(entry));
    event_entries.push(orch_hook_entry(orch_cli_command));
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
    let (changed, hooks_empty) = {
        let Some(hooks_object) = root.get_mut("hooks").and_then(Value::as_object_mut) else {
            return Ok(InstalledHookFile::new(
                relative_path.to_owned(),
                InstalledHookAction::Unchanged,
            ));
        };
        let Some(event_entries) =
            hooks_object.get_mut(ORCH_HOOK_EVENT).and_then(Value::as_array_mut)
        else {
            return Ok(InstalledHookFile::new(
                relative_path.to_owned(),
                InstalledHookAction::Unchanged,
            ));
        };
        let before = event_entries.len();
        event_entries.retain(|entry| !is_orch_hook_entry(entry));
        let changed = event_entries.len() != before;
        if event_entries.is_empty() {
            hooks_object.remove(ORCH_HOOK_EVENT);
        }
        let hooks_empty = hooks_object.is_empty();
        (changed, hooks_empty)
    };
    if hooks_empty
        && let Some(obj) = root.as_object_mut()
    {
        obj.remove("hooks");
    }
    if !changed {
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
    Ok(root.get("hooks").and_then(Value::as_object).is_some_and(|events| {
        events
            .values()
            .any(|entries| entries.as_array().is_some_and(|arr| arr.iter().any(is_orch_hook_entry)))
    }))
}

fn ensure_hooks_object<'a>(
    root: &'a mut Value,
    relative_path: &str,
) -> Result<&'a mut Map<String, Value>, PortError> {
    if let Some(hooks) = root.get("hooks") {
        if !hooks.is_object() {
            return Err(PortError::Validation(format!(
                "refusing incompatible hooks JSON (expected object): {relative_path}"
            )));
        }
    } else if let Some(obj) = root.as_object_mut() {
        obj.insert("hooks".to_owned(), Value::Object(Map::new()));
    }
    root.get_mut("hooks")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| PortError::Validation(format!("invalid hooks object: {relative_path}")))
}

fn orch_event_entries_mut(
    hooks_object: &mut Map<String, Value>,
) -> Result<&mut Vec<Value>, PortError> {
    if !hooks_object.contains_key(ORCH_HOOK_EVENT) {
        hooks_object.insert(ORCH_HOOK_EVENT.to_owned(), Value::Array(vec![]));
    }
    hooks_object.get_mut(ORCH_HOOK_EVENT).and_then(Value::as_array_mut).ok_or_else(|| {
        PortError::Validation(format!(
            "refusing incompatible hooks event entries for {ORCH_HOOK_EVENT}"
        ))
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn merge_preserves_existing_hook_events() {
        let dir = TempDir::new().expect("dir");
        let settings = dir.path().join(".claude/settings.json");
        fs::create_dir_all(settings.parent().expect("parent")).expect("mkdir");
        let initial = json!({
            "hooks": {
                "PreToolUse": [{
                    "matcher": "*",
                    "hooks": [{ "type": "command", "command": "user-hook.sh" }]
                }]
            }
        });
        fs::write(&settings, serde_json::to_vec_pretty(&initial).expect("json")).expect("write");
        merge_settings_hooks(dir.path(), ".claude/settings.json", "orch flow check --project p1")
            .expect("merge");
        let after: Value =
            serde_json::from_slice(&fs::read(&settings).expect("read")).expect("parse");
        let pre = after["hooks"]["PreToolUse"].as_array().expect("pre");
        assert_eq!(pre.len(), 1);
        assert_eq!(pre[0]["hooks"][0]["command"], "user-hook.sh");
        let stop = after["hooks"][ORCH_HOOK_EVENT].as_array().expect("stop");
        assert!(stop.iter().any(is_orch_hook_entry));
        remove_settings_hooks(dir.path(), ".claude/settings.json").expect("remove");
        let final_doc: Value =
            serde_json::from_slice(&fs::read(&settings).expect("read")).expect("parse");
        assert_eq!(final_doc["hooks"]["PreToolUse"], initial["hooks"]["PreToolUse"]);
        assert!(final_doc["hooks"].get(ORCH_HOOK_EVENT).is_none());
    }

    #[test]
    fn merge_rejects_incompatible_hooks_array() {
        let dir = TempDir::new().expect("dir");
        let rel = ".claude/settings.json";
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, r#"{"hooks":[]}"#).expect("write");
        let err = merge_settings_hooks(dir.path(), rel, "orch flow check --project p1")
            .expect_err("array");
        assert!(matches!(err, PortError::Validation(_)));
        let contents = fs::read_to_string(&path).expect("read");
        assert_eq!(contents.trim(), r#"{"hooks":[]}"#);
    }
}
