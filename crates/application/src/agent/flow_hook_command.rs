//! Shell command written into Tier 3 CLI hook settings.

use domain::ProjectId;

/// Builds the `cs flow check` command agents invoke (project id, quoted when needed).
pub fn flow_check_command(project_id: &ProjectId) -> String {
    let id = project_id.as_str();
    let quoted = shell_single_quote(id);
    format!("cs flow check --project {quoted}")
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
    use domain::ProjectId;

    #[test]
    fn uses_project_id_not_path() {
        let id = ProjectId::new("studio-main").expect("id");
        let cmd = flow_check_command(&id);
        assert_eq!(cmd, "cs flow check --project studio-main");
    }

    #[test]
    fn never_uses_filesystem_path() {
        let id = ProjectId::new("my-repo").expect("id");
        let cmd = flow_check_command(&id);
        assert!(cmd.starts_with("cs flow check --project "));
        assert!(!cmd.contains("/tmp"));
        assert!(!cmd.contains(".code"));
    }
}
