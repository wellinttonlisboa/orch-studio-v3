//! Shared project-scoped doctor checks (no global environment probes).

use orch_domain::{
    CheckCategory, CheckId, CheckSeverity, DoctorCheck, GitWorkspaceInspection, Project,
};

use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{
    OrchProjectConfigReader, OrchProjectConfigSnapshot, WorkspaceInspector,
};
use crate::shared::ports::PortError;

/// Preloaded git and orch config for a project path.
#[derive(Debug, Clone)]
pub struct ProjectDoctorSnapshots {
    /// Git inspection already loaded for the workspace root.
    pub git: GitWorkspaceInspection,
    /// Orch config layout and policy already loaded for the workspace root.
    pub config: OrchProjectConfigSnapshot,
}

/// Collects project doctor checks using optional preloaded snapshots.
pub async fn collect_project_doctor_checks(
    inspector: &dyn WorkspaceInspector,
    git_inspector: Option<&dyn GitWorkspaceInspector>,
    project_config: Option<&dyn OrchProjectConfigReader>,
    project: &Project,
    snapshots: Option<ProjectDoctorSnapshots>,
) -> Result<Vec<DoctorCheck>, PortError> {
    let mut checks = Vec::new();

    checks.push(doctor_check(
        "project_registered",
        CheckCategory::Workspace,
        CheckSeverity::Pass,
        "doctor.project_registered.title",
        None,
        None,
        None,
    )?);

    let path = project.path().as_str();
    let writable = inspector.is_writable(path).await?;
    checks.push(if writable {
        doctor_check(
            "project_writable",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.project_writable.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "project_writable",
            CheckCategory::Workspace,
            CheckSeverity::Fail,
            "doctor.project_writable.title",
            Some(path.to_owned()),
            None,
            Some("doctor.project_writable.remediation"),
        )?
    });

    let analysis = inspector.analyze(path).await?;
    checks.push(if analysis.directory_exists() {
        doctor_check(
            "project_directory",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.project_directory.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "project_directory",
            CheckCategory::Workspace,
            CheckSeverity::Fail,
            "doctor.project_directory.title",
            Some(path.to_owned()),
            None,
            Some("doctor.project_directory.remediation"),
        )?
    });

    if analysis.is_git_repo() {
        checks.push(doctor_check(
            "project_git",
            CheckCategory::Git,
            CheckSeverity::Pass,
            "doctor.project_git.title",
            analysis.git_branch().map(str::to_owned),
            None,
            None,
        )?);
    } else {
        checks.push(doctor_check(
            "project_git",
            CheckCategory::Git,
            CheckSeverity::Warn,
            "doctor.project_git.title",
            None,
            None,
            Some("doctor.project_git.remediation"),
        )?);
    }

    checks.push(if analysis.has_orch_v3() {
        doctor_check(
            "orch_v3_layout",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.orch_v3.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "orch_v3_layout",
            CheckCategory::Workspace,
            CheckSeverity::Warn,
            "doctor.orch_v3.title",
            None,
            None,
            Some("doctor.orch_v3.remediation"),
        )?
    });

    checks.push(if analysis.has_agents_md() {
        doctor_check(
            "agents_md",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.agents_md.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "agents_md",
            CheckCategory::Workspace,
            CheckSeverity::Warn,
            "doctor.agents_md.title",
            None,
            None,
            Some("doctor.agents_md.remediation"),
        )?
    });

    let (git_snapshot, config_snapshot) = if let Some(preloaded) = snapshots {
        (preloaded.git, preloaded.config)
    } else {
        let (Some(git), Some(config)) = (git_inspector, project_config) else {
            return Ok(checks);
        };
        let git_snapshot = git.inspect(project.path()).await?;
        let config_snapshot = config.read(project.path()).await?;
        (git_snapshot, config_snapshot)
    };

    let layout = config_snapshot.layout();

    checks.push(if layout.project_toml_valid() {
        doctor_check(
            "project_toml",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.project_toml.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "project_toml",
            CheckCategory::Workspace,
            CheckSeverity::Fail,
            "doctor.project_toml.title",
            None,
            None,
            Some("doctor.project_toml.remediation"),
        )?
    });

    checks.push(if layout.has_constitution() {
        doctor_check(
            "project_constitution",
            CheckCategory::Workspace,
            CheckSeverity::Pass,
            "doctor.project_constitution.title",
            None,
            None,
            None,
        )?
    } else {
        doctor_check(
            "project_constitution",
            CheckCategory::Workspace,
            CheckSeverity::Warn,
            "doctor.project_constitution.title",
            None,
            None,
            Some("doctor.project_constitution.remediation"),
        )?
    });

    if git_snapshot.has_git() {
        let base = config_snapshot
            .git_policy()
            .map(|policy| policy.default_base_branch().to_owned())
            .or_else(|| git_snapshot.suggested_default_base_branch().map(str::to_owned));
        let resolvable = base.as_ref().is_some_and(|branch| {
            git_snapshot.local_branches().iter().any(|b| b == branch)
                || git_snapshot.remote_branches().iter().any(|b| b == branch)
        });
        checks.push(if resolvable {
            doctor_check(
                "default_base_branch",
                CheckCategory::Git,
                CheckSeverity::Pass,
                "doctor.default_base_branch.title",
                base,
                None,
                None,
            )?
        } else {
            doctor_check(
                "default_base_branch",
                CheckCategory::Git,
                CheckSeverity::Fail,
                "doctor.default_base_branch.title",
                base,
                None,
                Some("doctor.default_base_branch.remediation"),
            )?
        });
    }

    if let Some(config_reader) = project_config {
        let mcp_valid = config_reader.mcp_config_valid(project.path()).await?;
        checks.push(if mcp_valid {
            doctor_check(
                "project_mcp",
                CheckCategory::Workspace,
                CheckSeverity::Pass,
                "doctor.project_mcp.title",
                None,
                None,
                None,
            )?
        } else {
            doctor_check(
                "project_mcp",
                CheckCategory::Workspace,
                CheckSeverity::Warn,
                "doctor.project_mcp.title",
                None,
                None,
                Some("doctor.project_mcp.remediation"),
            )?
        });
    }

    Ok(checks)
}

fn doctor_check(
    id: &str,
    category: CheckCategory,
    severity: CheckSeverity,
    title_key: &str,
    detail: Option<String>,
    subtitle: Option<String>,
    remediation_key: Option<&str>,
) -> Result<DoctorCheck, PortError> {
    let check_id = CheckId::new(id).map_err(|e| PortError::Validation(e.to_string()))?;
    Ok(DoctorCheck::new(
        check_id,
        category,
        severity,
        title_key,
        detail,
        subtitle,
        remediation_key.map(str::to_owned),
    ))
}
