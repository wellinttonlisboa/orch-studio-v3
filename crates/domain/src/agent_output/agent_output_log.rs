//! [`AgentOutputLog`].

use super::{
    AgentAsk, AgentItem, AgentItemKind, AgentItemState, AgentOutputChange, AgentRequest,
    AgentRequestAnswer, AgentRequestError, AgentUsage, ContextWindow, UsageLimit,
};

/// Longest output kept for an item, in bytes. The end is what tells how it went.
const MAX_OUTPUT: usize = 24 * 1024;
/// Most items kept in a run; what comes later still counts for usage and answer.
const MAX_ITEMS: usize = 5_000;
const PLAN: &str = "plan";

/// Everything known about what an agent did in one run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AgentOutputLog {
    /// In the order they began.
    pub items: Vec<AgentItem>,
    /// Usage so far.
    pub usage: AgentUsage,
    /// How much of the memory of the model is taken, when told.
    pub context: Option<ContextWindow>,
    /// Name of the session in the CLI, and whether it sums it up when asked.
    pub session: Option<(String, bool)>,
    /// Set when the plan of the person ran out.
    pub limit: Option<UsageLimit>,
    /// Model, when the CLI tells it.
    pub model: Option<String>,
    /// Answer, when the CLI tells which text it is.
    pub answer: Option<String>,
    /// Items that printed something that nobody was told about yet.
    pub printed: Vec<String>,
    /// When the run began. A thought that arrives whole began at the item before it, or then.
    pub opened_at: Option<u64>,
}

/// What a change made different, for who is watching.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentOutputUpdate {
    /// An item as it is now.
    Item(AgentItem),
    /// The usage as it is now.
    Usage(AgentUsage),
    /// How much of the memory of the model is taken now.
    Context(ContextWindow),
    /// The plan of the person ran out.
    Limit(UsageLimit),
    /// Model that answers.
    Model(String),
}

impl AgentOutputLog {
    /// Takes a change in, and says what is different.
    pub fn apply(&mut self, change: AgentOutputChange, now: u64) -> Option<AgentOutputUpdate> {
        match change {
            AgentOutputChange::Started { id, parent_id, kind } => {
                self.put(id, parent_id, kind, now)
            }
            AgentOutputChange::Appended { id, reasoning, text } => {
                self.append(id, reasoning, &text, now)
            }
            AgentOutputChange::Printed { id, text, whole } => {
                self.print(id, &text, whole);
                None
            }
            AgentOutputChange::Finished { id, state, kind, output } => {
                self.finish(id, state, kind, &output, now)
            }
            AgentOutputChange::Asked { id, kind, ask } => self.ask(id, kind, ask, now),
            AgentOutputChange::Withdrawn { id } => {
                let item = self.items.iter_mut().rfind(|item| item.id == id && item.waits())?;
                item.request = None;
                Some(AgentOutputUpdate::Item(item.clone()))
            }
            AgentOutputChange::Plan(steps) => {
                self.put(PLAN.to_owned(), None, AgentItemKind::Plan { steps }, now)
            }
            AgentOutputChange::Usage(usage) => (self.usage != usage).then(|| {
                self.usage = usage;
                AgentOutputUpdate::Usage(usage)
            }),
            AgentOutputChange::Context { used, size } => {
                let now = ContextWindow::read(self.context, used, size);
                let news = now.filter(|_| now != self.context)?;
                self.context = now;
                Some(AgentOutputUpdate::Context(news))
            }
            AgentOutputChange::Session { id, sums_up } => {
                self.session = Some((id, sums_up));
                None
            }
            AgentOutputChange::Limit(limit) => {
                self.limit = Some(limit);
                Some(AgentOutputUpdate::Limit(limit))
            }
            AgentOutputChange::Model(model) => (self.model.as_ref() != Some(&model)).then(|| {
                self.model = Some(model.clone());
                AgentOutputUpdate::Model(model)
            }),
            AgentOutputChange::Answer(answer) => {
                self.answer = Some(answer);
                None
            }
        }
    }

    /// Items as they are after what they printed. A command may print a thousand lines in a second,
    /// so whoever shows them asks from time to time.
    ///
    /// `clean` hides what nobody may see. It comes in pieces, so only the whole can be cleaned.
    pub fn take_printed(&mut self, clean: impl Fn(&str) -> String) -> Vec<AgentItem> {
        let printed = std::mem::take(&mut self.printed);
        let own = self
            .items
            .iter_mut()
            .filter(|item| item.state == AgentItemState::InProgress && printed.contains(&item.id));
        own.map(|item| {
            item.output = clean(&item.output);
            item.clone()
        })
        .collect()
    }

    /// Gives the answer of a person to the item that waits for it.
    pub fn answer(
        &mut self,
        id: &str,
        answer: AgentRequestAnswer,
        now: u64,
    ) -> Result<&AgentItem, AgentRequestError> {
        let item = self.items.iter_mut().rfind(|item| item.id == id);
        let item = item.ok_or(AgentRequestError::NotWaiting)?;
        let open = item.state == AgentItemState::InProgress;
        let request = item.request.as_mut().filter(|_| open);
        request.ok_or(AgentRequestError::NotWaiting)?.take(answer, now)?;
        Ok(item)
    }

    /// Whether the agent stands still until a person answers.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.items.iter().any(AgentItem::waits)
    }

    /// Ends what is still open when the run ends, whatever the reason.
    pub fn settle(&mut self, state: AgentItemState, now: u64) -> Vec<AgentItem> {
        let open = self.items.iter_mut().filter(|item| item.state == AgentItemState::InProgress);
        open.map(|item| {
            // A text or a list has no end of its own.
            item.state = match item.kind {
                AgentItemKind::Message { .. }
                | AgentItemKind::Reasoning { .. }
                | AgentItemKind::Plan { .. } => AgentItemState::Completed,
                _ => state,
            };
            item.finished_at_unix_ms = Some(now);
            item.clone()
        })
        .collect()
    }

    /// The answer of the run: the one the CLI points to, or everything the agent said.
    #[must_use]
    pub fn answer_text(&self) -> String {
        if let Some(answer) = self.answer.as_deref().map(str::trim).filter(|own| !own.is_empty()) {
            return answer.to_owned();
        }
        let texts = |unknown: bool| -> Vec<&str> {
            let own = self.items.iter().filter(|item| item.parent_id.is_none());
            own.filter_map(|item| match &item.kind {
                AgentItemKind::Message { text } if !unknown => Some(text.trim()),
                AgentItemKind::Unknown { line } if unknown => Some(line),
                _ => None,
            })
            .collect()
        };
        let said = texts(false).join("\n\n");
        // A CLI too old for the format that was asked for answers in plain text.
        if said.is_empty() { texts(true).join("\n") } else { said }
    }

    fn put(
        &mut self,
        id: String,
        parent_id: Option<String>,
        kind: AgentItemKind,
        now: u64,
    ) -> Option<AgentOutputUpdate> {
        if let Some(item) = self.items.iter_mut().rfind(|item| item.id == id) {
            item.kind = kind;
            return Some(AgentOutputUpdate::Item(item.clone()));
        }
        if self.items.len() >= MAX_ITEMS {
            return None;
        }
        // Texts come whole or grow at the end; nothing goes on after another item begins.
        let done = matches!(
            kind,
            AgentItemKind::Message { .. }
                | AgentItemKind::Reasoning { .. }
                | AgentItemKind::ContextCompaction { .. }
                | AgentItemKind::Error { .. }
                | AgentItemKind::Unknown { .. }
        );
        let state = match kind {
            AgentItemKind::Error { .. } => AgentItemState::Failed,
            _ if done => AgentItemState::Completed,
            _ => AgentItemState::InProgress,
        };
        let earlier = self
            .items
            .last()
            .map(|item| item.finished_at_unix_ms.unwrap_or(item.started_at_unix_ms))
            .or(self.opened_at)
            .filter(|at| *at < now);
        let started = if done { earlier.unwrap_or(now) } else { now };
        let item = AgentItem {
            id,
            parent_id,
            kind,
            state,
            output: String::new(),
            request: None,
            started_at_unix_ms: started,
            finished_at_unix_ms: done.then_some(now),
        };
        self.items.push(item.clone());
        Some(AgentOutputUpdate::Item(item))
    }

    fn ask(
        &mut self,
        id: String,
        kind: AgentItemKind,
        ask: AgentAsk,
        now: u64,
    ) -> Option<AgentOutputUpdate> {
        if !self.items.iter().any(|item| item.id == id) {
            self.put(id.clone(), None, kind, now)?;
        }
        let item = self.items.iter_mut().rfind(|item| item.id == id)?;
        item.state = AgentItemState::InProgress;
        item.finished_at_unix_ms = None;
        item.request = Some(AgentRequest::new(ask, now));
        Some(AgentOutputUpdate::Item(item.clone()))
    }

    fn append(
        &mut self,
        id: String,
        reasoning: bool,
        more: &str,
        now: u64,
    ) -> Option<AgentOutputUpdate> {
        if let Some(item) = self.items.iter_mut().rfind(|item| item.id == id) {
            if let AgentItemKind::Message { text } | AgentItemKind::Reasoning { text } =
                &mut item.kind
            {
                text.push_str(more);
            }
            item.finished_at_unix_ms = Some(now);
            return Some(AgentOutputUpdate::Item(item.clone()));
        }
        let text = more.to_owned();
        let kind = if reasoning {
            AgentItemKind::Reasoning { text }
        } else {
            AgentItemKind::Message { text }
        };
        self.put(id, None, kind, now)
    }

    fn print(&mut self, id: String, text: &str, whole: bool) {
        let Some(item) = self.items.iter_mut().rfind(|item| item.id == id) else { return };
        if whole {
            item.output.clear();
        }
        item.output.push_str(text);
        let excess = item.output.len() - output_end(&item.output).len();
        item.output.drain(..excess);
        if !self.printed.contains(&id) {
            self.printed.push(id);
        }
    }

    fn finish(
        &mut self,
        id: String,
        state: AgentItemState,
        kind: Option<AgentItemKind>,
        output: &str,
        now: u64,
    ) -> Option<AgentOutputUpdate> {
        if !self.items.iter().any(|item| item.id == id) {
            self.put(id.clone(), None, kind.clone()?, now)?;
        }
        let item = self.items.iter_mut().rfind(|item| item.id == id)?;
        if let Some(kind) = kind {
            item.kind = kind;
        }
        item.state = state;
        if !output.is_empty() {
            output_end(output).clone_into(&mut item.output);
        }
        item.finished_at_unix_ms = Some(now);
        Some(AgentOutputUpdate::Item(item.clone()))
    }
}

fn output_end(output: &str) -> &str {
    let mut start = output.len().saturating_sub(MAX_OUTPUT);
    while !output.is_char_boundary(start) {
        start += 1;
    }
    &output[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(command: &str) -> AgentItemKind {
        AgentItemKind::Command { command: command.to_owned(), exit_code: None }
    }

    #[test]
    fn an_item_keeps_its_place_and_its_start_while_it_changes() {
        let mut log = AgentOutputLog::default();
        let started = |id: &str| AgentOutputChange::Started {
            id: id.to_owned(),
            parent_id: None,
            kind: command(id),
        };
        log.apply(started("a"), 1);
        log.apply(started("b"), 2);
        log.apply(
            AgentOutputChange::Finished {
                id: "a".to_owned(),
                state: AgentItemState::Failed,
                kind: None,
                output: "é".repeat(MAX_OUTPUT),
            },
            9,
        );
        let first = &log.items[0];
        assert_eq!((first.started_at_unix_ms, first.finished_at_unix_ms), (1, Some(9)));
        assert_eq!((first.state, first.output.len()), (AgentItemState::Failed, MAX_OUTPUT));

        let settled = log.settle(AgentItemState::Interrupted, 10);
        assert_eq!(settled.len(), 1);
        assert_eq!(log.items[1].state, AgentItemState::Interrupted);
    }

    #[test]
    fn a_thought_that_arrives_whole_lasts_from_the_event_before_it() {
        let mut log = AgentOutputLog { opened_at: Some(1_000), ..AgentOutputLog::default() };
        log.apply(AgentOutputChange::Model("claude".to_owned()), 5_200);
        log.apply(
            AgentOutputChange::Started {
                id: "think".to_owned(),
                parent_id: None,
                kind: AgentItemKind::Reasoning { text: "Look first".to_owned() },
            },
            5_200,
        );
        let thought = &log.items[0];
        assert_eq!((thought.started_at_unix_ms, thought.finished_at_unix_ms), (1_000, Some(5_200)));
    }

    #[test]
    fn an_agent_waits_until_it_is_answered_or_its_item_ends() {
        let mut log = AgentOutputLog::default();
        let asked = |id: &str| AgentOutputChange::Asked {
            id: id.to_owned(),
            kind: command("ls"),
            ask: AgentAsk::Permission {
                reason: String::new(),
                for_run: crate::agent_output::RunAllowance::None,
            },
        };
        log.apply(asked("a"), 1);
        log.apply(asked("b"), 2);
        assert!(log.waits());
        let item = log.answer("a", AgentRequestAnswer::AllowOnce, 5).expect("waits");
        assert!(!item.waits());
        assert!(log.waits());
        log.apply(AgentOutputChange::Withdrawn { id: "b".to_owned() }, 6);
        assert!(!log.waits());

        log.apply(asked("c"), 7);
        log.settle(AgentItemState::Interrupted, 8);
        assert!(!log.waits());
        let late = log.answer("c", AgentRequestAnswer::AllowOnce, 9).map(|_| ());
        assert_eq!(late, Err(AgentRequestError::NotWaiting));
    }

    #[test]
    fn the_answer_is_what_the_cli_points_to_or_everything_said() {
        let mut log = AgentOutputLog::default();
        for (id, text) in [("1", "Hel"), ("1", "lo"), ("2", "Bye")] {
            let change = AgentOutputChange::Appended {
                id: id.to_owned(),
                reasoning: false,
                text: text.to_owned(),
            };
            log.apply(change, 1);
        }
        assert_eq!(log.answer_text(), "Hello\n\nBye");
        log.apply(AgentOutputChange::Answer(" done ".to_owned()), 2);
        assert_eq!(log.answer_text(), "done");
    }

    #[test]
    fn an_end_without_a_beginning_is_kept_only_when_it_says_what_it_is() {
        let mut log = AgentOutputLog::default();
        let end = |kind| AgentOutputChange::Finished {
            id: "x".to_owned(),
            state: AgentItemState::Completed,
            kind,
            output: String::new(),
        };
        assert_eq!(log.apply(end(None), 1), None);
        assert!(log.apply(end(Some(command("ls"))), 1).is_some());
        assert_eq!(log.items[0].state, AgentItemState::Completed);
    }

    #[test]
    fn what_a_command_prints_is_told_once_and_only_while_it_runs() {
        let mut log = AgentOutputLog::default();
        let kind = AgentItemKind::Command { command: "make".to_owned(), exit_code: None };
        log.apply(AgentOutputChange::Started { id: "c".to_owned(), parent_id: None, kind }, 1);
        let print = |text: &str, whole| {
            let (id, text) = ("c".to_owned(), text.to_owned());
            AgentOutputChange::Printed { id, text, whole }
        };
        for part in ["a", "b"] {
            assert_eq!(log.apply(print(part, false), 2), None);
        }
        let told: Vec<_> = log
            .take_printed(|own| own.replace('a', "A"))
            .into_iter()
            .map(|item| item.output)
            .collect();
        assert_eq!(told, ["Ab"]);
        assert_eq!(log.take_printed(str::to_owned), []);
        log.apply(print("all", true), 3);
        assert_eq!(log.items[0].output, "all");
        log.apply(print(&"é".repeat(MAX_OUTPUT), false), 3);
        assert!(log.items[0].output.len() <= MAX_OUTPUT);
        let (id, output) = ("c".to_owned(), String::new());
        let state = AgentItemState::Completed;
        log.apply(AgentOutputChange::Finished { id, state, kind: None, output }, 4);
        assert_eq!(log.take_printed(str::to_owned), []);
    }
}
