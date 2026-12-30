//! [`ActivityEventKind`].

/// What changed in the live work of the studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityEventKind {
    /// A run began.
    RunStarted,
    /// A run is waiting for a person.
    NeedsYou,
    /// A run ended.
    RunFinished,
    /// The request queue changed.
    QueueChanged,
    /// The agents at work changed for another reason.
    ActivityChanged,
}

impl ActivityEventKind {
    /// Stable token of this kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RunStarted => "run_started",
            Self::NeedsYou => "needs_you",
            Self::RunFinished => "run_finished",
            Self::QueueChanged => "queue_changed",
            Self::ActivityChanged => "activity_changed",
        }
    }

    /// Parses a stored token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "run_started" => Some(Self::RunStarted),
            "needs_you" => Some(Self::NeedsYou),
            "run_finished" => Some(Self::RunFinished),
            "queue_changed" => Some(Self::QueueChanged),
            "activity_changed" => Some(Self::ActivityChanged),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ActivityEventKind;

    #[test]
    fn tokens_round_trip() {
        for kind in [
            ActivityEventKind::RunStarted,
            ActivityEventKind::NeedsYou,
            ActivityEventKind::RunFinished,
            ActivityEventKind::QueueChanged,
            ActivityEventKind::ActivityChanged,
        ] {
            assert_eq!(ActivityEventKind::from_str_token(kind.as_str()), Some(kind));
        }
        assert_eq!(ActivityEventKind::from_str_token("other"), None);
    }
}
