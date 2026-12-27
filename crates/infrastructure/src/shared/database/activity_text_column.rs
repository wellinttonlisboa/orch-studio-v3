//! How an [`ActivityText`] is kept in a column of text.

use std::collections::BTreeMap;

use domain::ActivityText;
use serde::{Deserialize, Serialize};

/// Words stay as they are, so this start tells a message apart.
const MESSAGE: &str = "{\"message\":";

#[derive(Serialize, Deserialize)]
struct StoredMessage {
    message: String,
    values: BTreeMap<String, String>,
}

pub fn write_activity_text(text: &ActivityText) -> String {
    match text {
        ActivityText::Written(words) => words.clone(),
        ActivityText::Message { code, values } => {
            let stored = StoredMessage { message: code.clone(), values: values.clone() };
            serde_json::to_string(&stored).unwrap_or_else(|_| code.clone())
        }
    }
}

pub fn read_activity_text(stored: String) -> ActivityText {
    let message = stored.starts_with(MESSAGE).then(|| serde_json::from_str(&stored));
    match message {
        Some(Ok(StoredMessage { message, values })) => {
            ActivityText::Message { code: message, values }
        }
        _ => ActivityText::Written(stored),
    }
}

#[cfg(test)]
mod tests {
    use super::{ActivityText, read_activity_text, write_activity_text};

    #[test]
    fn what_was_told_comes_back_the_same() {
        let told = [
            ActivityText::message("activity.verification").with("name", "a \"b\""),
            ActivityText::Written("cargo test".to_owned()),
            ActivityText::Written("{\"message\": broken".to_owned()),
        ];
        for text in told {
            assert_eq!(read_activity_text(write_activity_text(&text)), text);
        }
    }
}
