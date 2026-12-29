//! [`merge_blocks`].

use domain::{MERGE_BLOCK, MergeAnswer, MergeProposal, MergeSide};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Item {
    id: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default, rename = "use")]
    side: Option<String>,
    #[serde(default)]
    why: String,
}

/// What an agent proposed for each conflict. One that cannot be read is as if it was not there.
pub(super) fn merge_blocks(answer: &str) -> Vec<(String, MergeProposal)> {
    let label = format!("```{MERGE_BLOCK}");
    let blocks = answer.split(&label).skip(1);
    // The lines of a file may have a fence of their own, so the end is where the JSON ends.
    let arrays = blocks.filter_map(|own| {
        serde_json::Deserializer::from_str(own).into_iter::<Vec<Value>>().next()?.ok()
    });
    let items = arrays.flatten().filter_map(|own| serde_json::from_value::<Item>(own).ok());
    let proposals = items.filter_map(|own| {
        let answer = match (own.side.as_deref(), own.text) {
            (Some("project"), _) => MergeAnswer::Side(MergeSide::Project),
            (Some("conversation"), _) => MergeAnswer::Side(MergeSide::Conversation),
            (Some("both"), _) => MergeAnswer::Both,
            (_, Some(text)) => MergeAnswer::Text(text),
            (_, None) => return None,
        };
        Some((own.id, MergeProposal { answer, why: own.why.trim().to_owned() }))
    });
    proposals.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_lines_that_have_a_fence() {
        let answer = "Here.\n```code-merge\n[{\"id\":\"a\",\"text\":\"```sh\\nls\\n```\\n\",\
            \"why\":\"both \"},{\"id\":\"b\",\"use\":\"project\"},{\"id\":\"c\"},3]\n```\nDone.";
        let own = merge_blocks(answer);
        let text = MergeAnswer::Text("```sh\nls\n```\n".to_owned());
        assert_eq!(own[0].1, MergeProposal { answer: text, why: "both".to_owned() });
        assert_eq!((own.len(), &own[1].1.answer), (2, &MergeAnswer::Side(MergeSide::Project)));
        assert!(merge_blocks("```code-merge\nno\n```").is_empty());
    }
}
