//! [`Monologue`].

use domain::{AgentOutputChange, AgentRequestAnswer};

use super::{AgentDialogue, Heard};
use crate::agent::output::AgentOutputReader;

/// A CLI that got everything when it started, and only writes from then on.
pub struct Monologue(pub Box<dyn AgentOutputReader>);

impl AgentDialogue for Monologue {
    fn takes_answers(&self) -> bool {
        false
    }

    fn open(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn hear(&mut self, _raw: &str, shown: &str) -> Heard {
        self.0.read(shown).into()
    }

    fn answer(&mut self, _item_id: &str, _answer: &AgentRequestAnswer) -> Vec<String> {
        Vec::new()
    }

    fn end(&mut self) -> Vec<AgentOutputChange> {
        self.0.end()
    }
}
