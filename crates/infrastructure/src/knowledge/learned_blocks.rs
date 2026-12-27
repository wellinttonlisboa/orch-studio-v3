//! [`learned_blocks`].

use application::knowledge::services::Learned;
use domain::{LEARNED_BLOCK, MemoryKind};
use serde::Deserialize;

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    kind: String,
    text: String,
    #[serde(default)]
    replaces: Option<String>,
}

/// What an agent wrote in the blocks for it. One that cannot be read is as if it was not there:
/// the rest of the work counts anyway.
pub fn learned_blocks(answer: &str) -> Vec<Learned> {
    let label = format!("```{LEARNED_BLOCK}");
    let blocks = answer.split(&label).skip(1).filter_map(|own| own.split("```").next());
    let items = blocks.filter_map(|own| serde_json::from_str::<Vec<Item>>(own.trim()).ok());
    items
        .flatten()
        .map(|own| Learned {
            kind: MemoryKind::parse(&own.kind).unwrap_or(MemoryKind::Fact),
            text: own.text,
            replaces: own.replaces,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_what_it_can() {
        let answer = "Done.\n```code-memories\n[{\"kind\":\"caution\",\"text\":\"a\"},\
            {\"text\":\"b\",\"replaces\":\"m1\"}]\n```\n```code-memories\nnothing\n```";
        let own = learned_blocks(answer);
        assert_eq!(
            (own.len(), own[0].kind, own[1].kind),
            (2, MemoryKind::Caution, MemoryKind::Fact)
        );
        assert_eq!(own[1].replaces.as_deref(), Some("m1"));
        assert!(learned_blocks("No block").is_empty());
    }
}
