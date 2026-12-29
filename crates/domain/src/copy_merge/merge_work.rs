//! [`MergeWork`].

use std::collections::BTreeMap;

use super::merge_answer::MergeAnswer;
use super::merge_choice::MergeChoice;
use super::merge_proposal::MergeProposal;

/// What was decided and proposed until now, by the id of each conflict. One that changed has
/// another id, so what was said about it does not count anymore.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeWork {
    /// What an agent was asked about.
    pub asked: Vec<String>,
    /// What it answered.
    pub proposals: BTreeMap<String, MergeProposal>,
    /// What a person decided.
    pub choices: BTreeMap<String, MergeChoice>,
}

impl MergeWork {
    /// Whether nothing was asked or decided.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.asked.is_empty() && self.proposals.is_empty() && self.choices.is_empty()
    }

    /// How a conflict ends, when a person decided it.
    #[must_use]
    pub fn answer(&self, id: &str) -> Option<&MergeAnswer> {
        match self.choices.get(id)? {
            MergeChoice::Own(answer) => Some(answer),
            MergeChoice::Proposed => self.proposals.get(id).map(|own| &own.answer),
        }
    }

    /// Asks an agent about these. What was said about them before does not count anymore.
    pub fn ask(&mut self, ids: Vec<String>) {
        for id in &ids {
            self.proposals.remove(id);
            self.choices.remove(id);
        }
        self.asked = ids;
    }

    /// Takes what the agent answered, only about what it was asked.
    pub fn propose(&mut self, proposals: impl IntoIterator<Item = (String, MergeProposal)>) {
        for (id, proposal) in proposals {
            if self.asked.contains(&id) {
                self.proposals.insert(id, proposal);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MergeSide;

    #[test]
    fn a_proposal_counts_only_when_a_person_takes_it() {
        let own = |side| MergeProposal { answer: MergeAnswer::Side(side), why: String::new() };
        let mut work = MergeWork::default();
        work.choices.insert("a".to_owned(), MergeChoice::Own(MergeAnswer::Both));
        work.ask(vec!["a".to_owned()]);
        assert_eq!(work.answer("a"), None, "asked again, it is open again");
        work.propose([
            ("a".to_owned(), own(MergeSide::Project)),
            ("b".to_owned(), own(MergeSide::Project)),
        ]);
        assert_eq!((work.answer("a"), work.proposals.len()), (None, 1));
        work.choices.insert("a".to_owned(), MergeChoice::Proposed);
        assert_eq!(work.answer("a"), Some(&MergeAnswer::Side(MergeSide::Project)));
    }
}
