//! [`AgentUpdateCommand`].

use std::fmt;

/// The command that updates a CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentUpdateCommand {
    /// Path of the program, or its name when it is looked for.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
}

impl AgentUpdateCommand {
    /// A command from its parts.
    #[must_use]
    pub fn new(program: impl Into<String>, args: &[&str]) -> Self {
        Self { program: program.into(), args: args.iter().map(|&own| own.to_owned()).collect() }
    }

    /// Name of the program, without its folder.
    #[must_use]
    pub fn program_name(&self) -> &str {
        self.program.rsplit(['/', '\\']).next().unwrap_or(&self.program)
    }
}

/// As a person would write it.
impl fmt::Display for AgentUpdateCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.program_name())?;
        self.args.iter().try_for_each(|own| {
            if own.contains(' ') {
                write!(formatter, " \"{own}\"")
            } else {
                write!(formatter, " {own}")
            }
        })
    }
}
