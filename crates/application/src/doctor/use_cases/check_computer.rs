//! [`check_computer`] what the app needs from this computer.

use domain::{
    CheckCategory, CheckRemedy, CheckSeverity, DetectedAgent, DoctorCheck, InstalledAgentsSnapshot,
};

use super::check_result::{passed, problem};
use crate::doctor::ports::EnvironmentProbe;
use crate::shared::ports::PortError;

/// Checks the computer. Only the agents that it has are told, and one is enough.
pub async fn check_computer(
    environment: &dyn EnvironmentProbe,
    agents: &InstalledAgentsSnapshot,
) -> Result<Vec<DoctorCheck>, PortError> {
    let git = environment.probe_git().await?;
    let git = if git.available {
        passed("git_cli", CheckCategory::Toolchain)?.with_detail(git.executable_path)
    } else {
        problem("git_cli", CheckCategory::Toolchain, CheckSeverity::Fail)?
    };
    let temp = if environment.probe_temp_writable().await? {
        passed("workspace_writable", CheckCategory::Environment)?
    } else {
        problem("workspace_writable", CheckCategory::Environment, CheckSeverity::Fail)?
    };
    let mut checks = vec![git, temp];
    let installed = agents.agents().iter().filter(|own| own.installed());
    let installed = installed.map(agent_found).collect::<Result<Vec<_>, _>>()?;
    if installed.is_empty() {
        let none = problem("no_agent", CheckCategory::Agents, CheckSeverity::Fail)?;
        checks.push(none.with_remedy(CheckRemedy::SeeAgents));
    }
    checks.extend(installed);
    Ok(checks)
}

fn agent_found(agent: &DetectedAgent) -> Result<DoctorCheck, PortError> {
    let id = format!("agent_{}", agent.kind().slug().as_str());
    Ok(passed(&id, CheckCategory::Agents)?
        .with_detail(agent.version_label().map(str::to_owned))
        .with_subtitle(agent.executable_path().map(str::to_owned)))
}
