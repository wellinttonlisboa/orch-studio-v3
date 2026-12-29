//! [`SkillFiles`].

use std::path::PathBuf;

use application::shared::ports::PortError;
use domain::{AgentTask, Skill};

use super::RunFiles;

/// Apart from the other files of the run, which may hold credentials.
const FOLDER: &str = "skills";

/// The skills of a run in files of its own, for a CLI whose agent reads one when it needs it.
pub(super) struct SkillFiles {
    /// Instructions of the agent, which say where each skill is.
    pub instructions: Option<String>,
    /// Folder that the agent has to read. Nothing else is in it.
    pub folder: Option<PathBuf>,
}

impl SkillFiles {
    pub fn write(task: &AgentTask, files: &RunFiles) -> Result<Self, PortError> {
        let relative = |skill: &Skill| format!("{FOLDER}/{}/SKILL.md", skill.slug().as_str());
        let skills = task.settings.skills();
        for skill in skills {
            files.write_text(&relative(skill), skill.body_markdown())?;
        }
        let place = |skill: &Skill| files.path().join(relative(skill)).display().to_string();
        let instructions = task.settings.instructions_on_demand(place);
        Ok(Self {
            instructions: instructions.map_err(PortError::rejected)?,
            folder: (!skills.is_empty()).then(|| files.path().join(FOLDER)),
        })
    }
}
