//! [`AgentRunOwner`].

use crate::agent_session::AgentSessionId;
use crate::board::CardId;

/// What an agent works for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentRunOwner {
    /// A card of the board.
    Card(CardId),
    /// A free conversation.
    Conversation(AgentSessionId),
}

impl AgentRunOwner {
    /// Kind and id in one text, for who keeps runs by their owner.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Card(id) => format!("card:{}", id.as_str()),
            Self::Conversation(id) => format!("conversation:{}", id.as_str()),
        }
    }

    /// The owner of a key, when it is one.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key.split_once(':')? {
            ("card", id) => CardId::new(id).ok().map(Self::Card),
            ("conversation", id) => AgentSessionId::new(id).ok().map(Self::Conversation),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_gives_its_owner_back() {
        let card = AgentRunOwner::Card(CardId::new("same").expect("id"));
        let talk = AgentRunOwner::Conversation(AgentSessionId::new("same").expect("id"));
        assert_ne!(card.key(), talk.key());
        for owner in [card, talk] {
            assert_eq!(AgentRunOwner::from_key(&owner.key()), Some(owner));
        }
        assert_eq!(AgentRunOwner::from_key("someone"), None);
    }
}
