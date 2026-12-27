//! [`Reason`].

use std::borrow::Cow;
use std::fmt;

/// Code of a refusal whose error has no code of its own.
const INVALID: &str = "request.invalid";

/// Why a request was refused. It holds no text for people: every client looks `code` up in the
/// catalogs of `locales/errors`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    code: Cow<'static, str>,
    subject: String,
    detail: Option<String>,
}

impl Reason {
    /// A reason with the name that its message mentions, or an empty one.
    #[must_use]
    pub fn new(code: &'static str, subject: impl Into<String>) -> Self {
        Self { code: Cow::Borrowed(code), subject: subject.into(), detail: None }
    }

    /// Adds the technical cause, for the log only.
    #[must_use]
    pub fn with_detail(mut self, cause: impl fmt::Display) -> Self {
        self.detail = Some(cause.to_string());
        self
    }

    /// Reads a domain error, which displays as `code` or `code: subject`. Anything else, such as
    /// the error of a library, only stays as a detail for the log.
    #[must_use]
    pub fn from_error(error: &impl fmt::Display) -> Self {
        let text = error.to_string();
        let (code, subject) = text.split_once(": ").unwrap_or((&text, ""));
        if is_code(code) {
            return Self {
                code: Cow::Owned(code.to_owned()),
                subject: subject.to_owned(),
                detail: None,
            };
        }
        Self { code: Cow::Borrowed(INVALID), subject: String::new(), detail: Some(text) }
    }

    /// Name of the message in the catalogs.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Name shown in the message.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Technical detail, for the log only.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.subject.as_str(), self.detail()) {
            ("", None) => formatter.write_str(&self.code),
            ("", Some(detail)) => write!(formatter, "{}: {detail}", self.code),
            (subject, _) => write!(formatter, "{}: {subject}", self.code),
        }
    }
}

fn is_code(text: &str) -> bool {
    let mut parts = text.split('.');
    let word = |part: Option<&str>| {
        part.is_some_and(|part| {
            !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        })
    };
    word(parts.next()) && word(parts.next()) && parts.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::Reason;

    #[test]
    fn a_domain_error_gives_its_code_and_subject() {
        let reason = Reason::from_error(&"card.not_found: card-1: x");
        assert_eq!((reason.code(), reason.subject()), ("card.not_found", "card-1: x"));
        let reason = Reason::from_error(&"git.empty_message");
        assert_eq!((reason.code(), reason.subject()), ("git.empty_message", ""));
    }

    #[test]
    fn the_text_of_a_library_never_becomes_a_message() {
        let reason = Reason::from_error(&"expected value at line 1");
        assert_eq!((reason.code(), reason.subject()), ("request.invalid", ""));
        assert_eq!(reason.detail(), Some("expected value at line 1"));
    }
}
