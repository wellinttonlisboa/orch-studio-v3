//! [`AgentUpdate`].

use thiserror::Error;

/// Lines that are kept of what the command wrote. The end is what tells why it failed.
const LINES: usize = 200;

/// Why an update did not work.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AgentUpdateFailure {
    /// This program was not found, or did not begin.
    #[error("agent_update.not_started: {0}")]
    NotStarted(String),
    /// It ended with this code.
    #[error("agent_update.exited: {0}")]
    Exited(i32),
    /// It took too long.
    #[error("agent_update.timed_out")]
    TimedOut,
    /// It ended well, and the version is still the same.
    #[error("agent_update.unchanged")]
    Unchanged,
}

/// Where an update is. One that worked is not kept: the new version tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentUpdateState {
    /// It waits for its turn, and for who works with the CLI to end.
    Waiting,
    /// Its command runs.
    Running,
    /// It did not work.
    Failed(AgentUpdateFailure),
}

/// An update that a person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentUpdate {
    state: AgentUpdateState,
    output: Vec<String>,
}

impl AgentUpdate {
    /// One that was just asked for.
    #[must_use]
    pub const fn asked() -> Self {
        Self { state: AgentUpdateState::Waiting, output: Vec::new() }
    }

    /// Where it is.
    #[must_use]
    pub const fn state(&self) -> &AgentUpdateState {
        &self.state
    }

    /// The end of what the command wrote.
    #[must_use]
    pub fn output(&self) -> &[String] {
        &self.output
    }

    /// Whether it still has something to do.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        matches!(self.state, AgentUpdateState::Waiting | AgentUpdateState::Running)
    }

    /// Its command begins.
    pub fn begin(&mut self) {
        self.state = AgentUpdateState::Running;
    }

    /// It did not work.
    pub fn fail(&mut self, failure: AgentUpdateFailure) {
        self.state = AgentUpdateState::Failed(failure);
    }

    /// The command wrote a line.
    pub fn write(&mut self, line: String) {
        if self.output.len() == LINES {
            self.output.remove(0);
        }
        self.output.push(line);
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentUpdate, LINES};

    #[test]
    fn only_the_end_of_the_output_is_kept() {
        let mut update = AgentUpdate::asked();
        for line in 0..=LINES {
            update.write(line.to_string());
        }
        assert_eq!(update.output().len(), LINES);
        assert_eq!(update.output()[0], "1");
    }
}
