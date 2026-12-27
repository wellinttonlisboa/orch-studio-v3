//! [`Call`] and [`Answer`].

use serde_json::Value;

/// The most that is read of an answer.
pub(super) const MAX_BYTES: usize = 16 * 1024 * 1024;

/// Something asked to the API.
pub(super) enum Call {
    /// A query. It only reads.
    Query(Value),
    /// A page of the REST API, as `projects/1/merge_requests`.
    Get(String),
    /// Something new in a page of the REST API.
    Post(String, Value),
}

/// What came back.
pub(super) struct Answer {
    /// Status of HTTP.
    pub(super) status: u16,
    /// The content.
    pub(super) body: Vec<u8>,
}

/// A text that can be a part of an address, as the path of a project.
pub(super) fn encoded(text: &str) -> String {
    use std::fmt::Write as _;
    text.bytes().fold(String::new(), |mut all, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            all.push(char::from(byte));
        } else {
            let _ = write!(all, "%{byte:02X}");
        }
        all
    })
}
