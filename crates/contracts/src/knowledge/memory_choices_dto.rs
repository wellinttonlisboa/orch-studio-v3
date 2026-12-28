//! [`MemoryChoicesDto`].

use application::knowledge::use_cases::GetMemoryChoicesOutput;
use domain::AgentKindSlug;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Choices about the memory. A missing one follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryChoicesDto {
    /// Whether agents are reminded of what is known about the project.
    pub remember: Option<bool>,
    /// What happens to what they learn: `ask`, `always`, or `never`.
    pub learn: Option<String>,
    /// Who finds what is about the same subject: `nobody`, `cli`, `computer`, `openai`, or `voyage`.
    pub subjects: Option<String>,
    /// Which CLI, when it is one.
    pub subjects_cli: Option<String>,
}

/// Choices of a level, and what comes out of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemorySettingsDto {
    /// What was chosen there.
    pub own: MemoryChoicesDto,
    /// With the general choices below.
    pub remembers: bool,
    /// With the general choices below.
    pub learns: String,
    /// With the general choices below.
    pub reads_subjects: String,
    /// With the general choices below.
    pub subjects_cli: Option<String>,
}

impl From<GetMemoryChoicesOutput> for MemorySettingsDto {
    fn from(value: GetMemoryChoicesOutput) -> Self {
        let learn = value.own.learn.map(|own| own.as_str().to_owned());
        let subjects = value.own.subjects.map(|own| own.as_str().to_owned());
        let cli = |own: Option<AgentKindSlug>| own.map(|own| own.as_str().to_owned());
        let subjects_cli = cli(value.own.subjects_cli);
        let own = MemoryChoicesDto { remember: value.own.remember, learn, subjects, subjects_cli };
        Self {
            own,
            remembers: value.remembers,
            learns: value.learns.as_str().to_owned(),
            reads_subjects: value.reads_subjects.as_str().to_owned(),
            subjects_cli: cli(value.subjects_cli),
        }
    }
}
