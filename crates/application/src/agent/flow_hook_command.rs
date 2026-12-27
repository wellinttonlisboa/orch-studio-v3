//! Shell command written into Tier 3 CLI hook settings.

use domain::{CommandName, ProjectId};

/// Builds the `flow check` command agents invoke (project id, quoted when needed), by the name
/// that the terminal calls Code Studio.
pub fn flow_check_command(project_id: &ProjectId, name: &CommandName) -> String {
    let id = project_id.as_str();
    let quoted = shell_single_quote(id);
    format!("{} flow check --project {quoted}", name.as_str())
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

    #[test]
    fn uses_project_id_not_path() {
        let id = ProjectId::new("studio-main").expect("id");
        let cmd = flow_check_command(&id, &CommandName::default());
        assert_eq!(cmd, "cs flow check --project studio-main");
    }

    #[test]
    fn never_uses_filesystem_path() {
        let id = ProjectId::new("my-repo").expect("id");
        let cmd = flow_check_command(&id, &CommandName::new("code-studio").expect("name"));
        assert!(cmd.starts_with("code-studio flow check --project "));
        assert!(!cmd.contains("/tmp"));
        assert!(!cmd.contains(".code"));
    }
}
