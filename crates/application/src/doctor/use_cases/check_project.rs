//! [`check_project`] what a project has and what it misses.

use domain::{CheckCategory, CheckRemedy, CheckSeverity, DoctorCheck, Project};

use super::check_result::{passed, problem};
use super::project_facts::ProjectFacts;
use crate::shared::ports::PortError;

/// Checks a project. Red is what is broken or missing, amber is what could be better.
pub fn check_project(
    project: &Project,
    facts: &ProjectFacts,
) -> Result<Vec<DoctorCheck>, PortError> {
    use CheckCategory::Workspace;
    let path = Some(project.path().as_str().to_owned());
    if !facts.folder.directory_exists() {
        // Without the folder nothing else can be told.
        let gone = problem("project_directory", Workspace, CheckSeverity::Fail)?;
        return Ok(vec![gone.with_detail(path).with_remedy(CheckRemedy::ChooseFolder)]);
    }
    let mut checks = vec![passed("project_directory", Workspace)?.with_detail(path.clone()), {
        if facts.writable {
            passed("project_writable", Workspace)?
        } else {
            problem("project_writable", Workspace, CheckSeverity::Fail)?
                .with_detail(path)
                .with_remedy(CheckRemedy::OpenTerminal)
        }
    }];
    checks.extend(check_git(facts)?);
    checks.extend(check_files(facts)?);
    Ok(checks)
}

fn check_git(facts: &ProjectFacts) -> Result<Vec<DoctorCheck>, PortError> {
    use CheckCategory::Git;
    let git = &facts.git;
    if !git.has_git() {
        let none = problem("project_git", Git, CheckSeverity::Warn)?;
        return Ok(vec![none.with_remedy(CheckRemedy::CreateRepository)]);
    }
    let branch = git.current_branch().map(str::to_owned);
    let mut checks = vec![passed("project_git", Git)?.with_detail(branch)];
    let mut branches = git.local_branches().iter().chain(git.remote_branches()).peekable();
    // A repository without commits has no branch to begin from yet.
    if branches.peek().is_some() {
        let policy = facts.config.git_policy(git)?;
        let base = policy.default_base_branch();
        let check = if branches.any(|own| own == base) {
            passed("default_base_branch", Git)?
        } else {
            problem("default_base_branch", Git, CheckSeverity::Fail)?
                .with_remedy(CheckRemedy::ChooseBaseBranch)
        };
        checks.push(check.with_detail(Some(base.to_owned())));
    }
    Ok(checks)
}

fn check_files(facts: &ProjectFacts) -> Result<Vec<DoctorCheck>, PortError> {
    use CheckCategory::Workspace;
    let layout = facts.config.layout();
    let mut checks = Vec::new();
    if layout.initialized() {
        checks.push(passed("project_folder", Workspace)?);
        checks.push(match facts.config.broken() {
            None => passed("project_config", Workspace)?,
            Some(broken) => problem("project_config", Workspace, CheckSeverity::Fail)?
                .with_detail(broken.line.map(|line| line.to_string()))
                .with_remedy(CheckRemedy::OpenConfig),
        });
    } else {
        checks.push(
            problem("project_folder", Workspace, CheckSeverity::Fail)?
                .with_remedy(CheckRemedy::PrepareProject),
        );
    }
    checks.push(if facts.folder.has_agents_md() {
        passed("agents_md", Workspace)?
    } else {
        problem("agents_md", Workspace, CheckSeverity::Fail)?
            .with_remedy(CheckRemedy::CreateAgentRules)
    });
    if layout.has_constitution() {
        checks.push(passed("project_constitution", Workspace)?);
    } else if layout.initialized() {
        // Preparing the project writes it too.
        checks.push(
            problem("project_constitution", Workspace, CheckSeverity::Warn)?
                .with_remedy(CheckRemedy::CreateConstitution),
        );
    }
    checks.push(if facts.mcp_valid {
        passed("project_mcp", Workspace)?
    } else {
        problem("project_mcp", Workspace, CheckSeverity::Fail)?.with_remedy(CheckRemedy::OpenMcp)
    });
    Ok(checks)
}
