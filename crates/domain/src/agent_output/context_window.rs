//! [`ContextWindow`].

/// How much of the memory of a model a run takes. A CLI that tells nothing has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextWindow {
    /// Tokens in it when the run first told.
    pub began_tokens: u64,
    /// Tokens in it now.
    pub used_tokens: u64,
    /// Most tokens that fit, when the CLI tells.
    pub size_tokens: Option<u64>,
}

impl ContextWindow {
    /// Whether the agent soon has to sum up what is in it. Unknown is no.
    #[must_use]
    pub fn is_nearly_full(self) -> bool {
        // The screen says it from the same point on.
        self.size_tokens.is_some_and(|size| size > 0 && self.used_tokens * 10 >= size * 8)
    }

    /// What is known after one more reading. Nothing until someone tells what is in it.
    #[must_use]
    pub fn read(known: Option<Self>, used: Option<u64>, size: Option<u64>) -> Option<Self> {
        let used_tokens = used.or_else(|| known.map(|own| own.used_tokens))?;
        Some(Self {
            began_tokens: known.map_or(used_tokens, |own| own.began_tokens),
            used_tokens,
            size_tokens: size.or_else(|| known.and_then(|own| own.size_tokens)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ContextWindow;

    #[test]
    fn a_reading_keeps_what_the_one_before_told() {
        assert_eq!(ContextWindow::read(None, None, Some(9)), None);
        let first = ContextWindow::read(None, Some(3), None);
        let last = ContextWindow::read(ContextWindow::read(first, Some(5), None), None, Some(9));
        let whole = ContextWindow { began_tokens: 3, used_tokens: 5, size_tokens: Some(9) };
        assert_eq!(last, Some(whole));
    }
}
