//! [`learning_request`].

use std::fmt::Write as _;

use super::Memory;

/// Label of the block where an agent tells what it learned.
pub const LEARNED_BLOCK: &str = "code-memories";
/// The agent only needs enough to not say the same again.
const MOST_KNOWN: usize = 6_000;

/// Asks an agent for what is worth to know the next time, up to `most` things. It sees what is
/// known, to repeat nothing and to tell what changed.
#[must_use]
pub fn learning_request(most: usize, known: &[Memory]) -> String {
    let mut all = format!(
        "Think of the agents that will work on this project later and know nothing about this \
         work. Tell what was learned here that would save them time or keep them from a mistake: \
         a decision and its reason, how something is done, a caution, or a fact that the files do \
         not say. Most work teaches nothing of the kind, and then the list is empty. Leave out \
         what was done, what the files or the documents already say, what you only suppose, and \
         every password, key, and token.\n\n\
         Answer with a fenced ```{LEARNED_BLOCK}``` block that has a JSON array with at most \
         {most} items: [{{\"kind\":\"decision|how_to|caution|fact\",\"text\":\"...\",\
         \"replaces\":null}}]. Each text says one thing, in one or two sentences that make sense \
         alone, in the language of the person."
    );
    if !known.is_empty() {
        all.push_str(
            " Do not repeat what is known, listed below. When something there is not true \
             anymore, put its id in \"replaces\".\n",
        );
        let mut room = MOST_KNOWN;
        for own in known {
            let size = own.text().chars().count();
            if size > room {
                continue;
            }
            room -= size;
            let _ = write!(all, "\n- {}: {}", own.id().as_str(), own.text().replace('\n', " "));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::learning_request;
    use crate::{Memory, MemoryId, MemoryKind, MemoryOwner};

    #[test]
    fn the_agent_sees_what_is_known() {
        assert!(!learning_request(3, &[]).contains("Do not repeat"));
        let id = MemoryId::new("m1").expect("id");
        let own = Memory::new(id, MemoryOwner::Team, MemoryKind::Fact, "one\ntwo", 1);
        let text = learning_request(3, &[own.expect("memory")]);
        assert!(text.contains("at most 3 items"));
        assert!(text.ends_with("\n- m1: one two"));
    }
}
