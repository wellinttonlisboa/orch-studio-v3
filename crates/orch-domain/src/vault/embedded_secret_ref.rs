//! Finds vault references inside longer texts.

use std::ops::Range;

use super::secret_ref::SecretRef;

/// First `vault:<scope>/<KEY>` in `text`, with its position, as in `Bearer vault:global/TOKEN`.
#[must_use]
pub fn embedded_secret_ref(text: &str) -> Option<(Range<usize>, SecretRef)> {
    let start = text.find("vault:")?;
    let slash = start + text[start..].find('/')?;
    let is_key = |ch: char| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_';
    let key = &text[slash + 1..];
    let end = slash + 1 + key.find(|ch| !is_key(ch)).unwrap_or(key.len());
    SecretRef::parse(&text[start..end]).ok().map(|reference| (start..end, reference))
}

#[cfg(test)]
mod tests {
    use super::embedded_secret_ref;

    #[test]
    fn finds_the_reference_and_its_place() {
        let text = "Authorization: Bearer vault:project:demo/JIRA_TOKEN;v=1";
        let (range, reference) = embedded_secret_ref(text).expect("reference");
        assert_eq!(&text[range], "vault:project:demo/JIRA_TOKEN");
        assert_eq!(reference.canonical(), "vault:project:demo/JIRA_TOKEN");
    }

    #[test]
    fn plain_text_has_none() {
        for text in ["LOG=info", "vault:", "vault:global/", "vault:nowhere/KEY"] {
            assert!(embedded_secret_ref(text).is_none(), "{text}");
        }
    }
}
