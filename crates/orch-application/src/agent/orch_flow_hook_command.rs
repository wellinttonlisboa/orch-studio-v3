//! Shell command written into Tier 3 CLI hook settings.

use orch_domain::ProjectId;

/// Builds the `orch flow check` command agents invoke (project id, quoted when needed).
pub fn orch_flow_check_command(project_id: &ProjectId) -> String {
    let id = project_id.as_str();
    let quoted = shell_single_quote(id);
    format!("orch flow check --project {quoted}")
}

fn shell_single_quote(value: &str) -> String {
    if value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '/') {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\"'\"'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orch_domain::ProjectId;

    #[test]
    fn uses_project_id_not_path() {
        let id = ProjectId::new("studio-main").expect("id");
        let cmd = orch_flow_check_command(&id);
        assert_eq!(cmd, "orch flow check --project studio-main");
    }

    #[test]
    fn never_uses_filesystem_path() {
        let id = ProjectId::new("my-repo").expect("id");
        let cmd = orch_flow_check_command(&id);
        assert!(cmd.starts_with("orch flow check --project "));
        assert!(!cmd.contains("/tmp"));
        assert!(!cmd.contains(".orch-v3"));
    }
}
