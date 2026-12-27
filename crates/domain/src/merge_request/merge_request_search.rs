//! [`MergeRequestSearch`].

/// Which merge requests a person wants to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MergeRequestView {
    /// The ones that wait.
    #[default]
    Open,
    /// Of these, the ones of the person.
    Mine,
    /// Of these, the ones where a review was asked from the person.
    ToReview,
    /// The ones that went in.
    Merged,
}

/// What a list of merge requests has.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeRequestSearch {
    /// Which ones.
    pub view: MergeRequestView,
    /// Part of the title, a whole branch, or the number.
    pub text: String,
    /// Where the last page ended, as the server said it.
    pub after: Option<String>,
}

impl MergeRequestView {
    /// Reads a token: `open`, `mine`, `to_review`, or `merged`.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "open" => Some(Self::Open),
            "mine" => Some(Self::Mine),
            "to_review" => Some(Self::ToReview),
            "merged" => Some(Self::Merged),
            _ => None,
        }
    }
}

impl MergeRequestSearch {
    /// The number of a merge request, when that is what was written, as `87` or `!87`.
    #[must_use]
    pub fn number(&self) -> Option<u64> {
        let text = self.text.trim();
        text.strip_prefix('!').unwrap_or(text).parse().ok()
    }

    /// The text, when it could be a whole branch.
    #[must_use]
    pub fn branch(&self) -> Option<&str> {
        let text = self.text.trim();
        (!text.is_empty() && !text.contains(char::is_whitespace)).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_may_be_a_number_or_a_branch() {
        let search =
            |text: &str| MergeRequestSearch { text: text.to_owned(), ..Default::default() };
        assert_eq!((search(" !87 ").number(), search("87").number()), (Some(87), Some(87)));
        assert_eq!((search("fix 87").number(), search("fix 87").branch()), (None, None));
        assert_eq!((search("feat/a").branch(), search(" ").branch()), (Some("feat/a"), None));
    }
}
