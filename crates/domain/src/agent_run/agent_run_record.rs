//! [`AgentRunRecord`].

use super::{AgentRunEvent, AgentRunFailure, AgentRunSnapshot, AgentRunStatus};
use crate::agent_output::{
    AgentItem, AgentItemState, AgentOutputChange, AgentOutputLog, AgentRequestAnswer,
    AgentRequestError,
};

/// Most raw output kept, in bytes: the end of it.
const MAX_RAW: usize = 256 * 1024;

/// A run and all that it did.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentRunRecord {
    /// The run.
    pub snapshot: AgentRunSnapshot,
    /// What the agent said and did.
    pub log: AgentOutputLog,
    /// The end of what the program wrote, as it came.
    pub raw: String,
    /// Bytes that the program wrote before what is in `raw`.
    pub raw_start: u64,
    /// Why it failed.
    pub failure: Option<AgentRunFailure>,
}

impl AgentRunRecord {
    /// A run that did nothing yet.
    #[must_use]
    pub fn new(snapshot: AgentRunSnapshot) -> Self {
        let opened_at = snapshot.started_at_unix_ms();
        Self {
            snapshot,
            log: AgentOutputLog { opened_at: Some(opened_at), ..AgentOutputLog::default() },
            raw: String::new(),
            raw_start: 0,
            failure: None,
        }
    }

    /// Keeps a piece of raw output.
    pub fn keep_raw(&mut self, text: &str) {
        self.raw.push_str(text);
        // Cut only now and then: each cut moves everything.
        if self.raw.len() > 2 * MAX_RAW {
            self.trim_raw();
        }
    }

    /// Takes in a change of the output, and says what is different.
    pub fn apply(&mut self, change: AgentOutputChange, now: u64) -> Option<AgentRunEvent> {
        let update = self.log.apply(change, now);
        self.snapshot.wait_for_person(self.log.waits());
        update.map(AgentRunEvent::from)
    }

    /// Gives the answer of a person to the item that waits for it.
    pub fn answer(
        &mut self,
        item_id: &str,
        answer: AgentRequestAnswer,
        now: u64,
    ) -> Result<AgentItem, AgentRequestError> {
        let item = self.log.answer(item_id, answer, now)?.clone();
        self.snapshot.wait_for_person(self.log.waits());
        Ok(item)
    }

    /// Ends the run, and says what is different in its items.
    pub fn end(
        &mut self,
        status: AgentRunStatus,
        failure: Option<AgentRunFailure>,
        now: u64,
    ) -> Vec<AgentRunEvent> {
        self.snapshot.end(status, now);
        self.failure = failure;
        self.trim_raw();
        let items = self.log.settle(
            if status == AgentRunStatus::Completed {
                AgentItemState::Completed
            } else {
                AgentItemState::Interrupted
            },
            now,
        );
        items.into_iter().map(AgentRunEvent::Item).collect()
    }

    /// Ends a run whose app closed in the middle, at the last time that something happened in it.
    pub fn interrupt(&mut self) {
        let items = self.log.items.iter();
        let times =
            items.flat_map(|item| [Some(item.started_at_unix_ms), item.finished_at_unix_ms]);
        let last = times.flatten().fold(self.snapshot.started_at_unix_ms(), u64::max);
        let failure = AgentRunFailure::new("agent_run.interrupted", "");
        self.end(AgentRunStatus::Failed, Some(failure), last);
    }

    /// Leaves whole lines at the end.
    fn trim_raw(&mut self) {
        let Some(mut start) = self.raw.len().checked_sub(MAX_RAW) else { return };
        while !self.raw.is_char_boundary(start) {
            start += 1;
        }
        let start = self.raw[start..].find('\n').map_or(start, |end| start + end + 1);
        self.raw.drain(..start);
        self.raw_start += u64::try_from(start).unwrap_or(u64::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_output::AgentItemKind;
    use crate::agent_run::{AgentRunId, AgentRunOwner, AgentRunSnapshotParams};
    use crate::board::{CardId, CardStage};

    fn record() -> AgentRunRecord {
        AgentRunRecord::new(AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new("run").expect("id"),
            owner: AgentRunOwner::Card(CardId::new("card").expect("id")),
            stage: Some(CardStage::Implement),
            provider_slug: "codex_cli".to_owned(),
            status: AgentRunStatus::Running,
            takes_answers: true,
            started_at_unix_ms: 1,
            finished_at_unix_ms: None,
        }))
    }

    #[test]
    fn raw_output_keeps_whole_lines_of_its_end() {
        let mut record = record();
        for number in 0..100_000 {
            record.keep_raw(&format!("line é {number}\n"));
        }
        record.end(AgentRunStatus::Completed, None, 2);
        assert!(record.raw.len() <= MAX_RAW);
        assert!(record.raw.starts_with("line é ") && record.raw.ends_with("99999\n"));
    }

    #[test]
    fn a_stopped_run_leaves_nothing_in_progress() {
        let mut record = record();
        let kind = AgentItemKind::Command { command: "sleep 9".to_owned(), exit_code: None };
        record.apply(AgentOutputChange::Started { id: "1".to_owned(), parent_id: None, kind }, 2);
        assert_eq!(record.end(AgentRunStatus::Stopped, None, 7).len(), 1);
        assert_eq!(record.log.items[0].state, AgentItemState::Interrupted);
        assert_eq!(record.snapshot.finished_at_unix_ms(), Some(7));
    }
}
